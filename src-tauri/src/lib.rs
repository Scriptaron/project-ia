use std::sync::Arc;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager, WindowEvent};

pub mod application;
pub mod commands;
pub mod domain;
pub mod infra;
pub mod state;

use crate::domain::conversation::ConversationStore;
use crate::domain::settings::{SettingsStore, resolve_model};
use crate::infra::json_persona::JsonPersonaStore;
use crate::infra::ollama::OllamaProvider;
use crate::infra::sqlite_conversation::SqliteConversation;
use crate::infra::sqlite_settings::SqliteSettings;
use crate::state::AppState;
use tokio::sync::Mutex;

struct VisibleBounds {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

static VISIBLE_BOUNDS: OnceLock<VisibleBounds> = OnceLock::new();

fn visible_bounds() -> &'static VisibleBounds {
    VISIBLE_BOUNDS.get_or_init(|| {
        let manifest: serde_json::Value =
            serde_json::from_str(include_str!("../../src/assets/nextrap/v0/manifest.json"))
                .expect("manifesto v0 inválido");
        let bounds = &manifest["frames"][0]["visibleBounds"];
        VisibleBounds {
            x: bounds["x"].as_f64().unwrap_or(0.27) as f32,
            y: bounds["y"].as_f64().unwrap_or(0.04) as f32,
            w: bounds["w"].as_f64().unwrap_or(0.45) as f32,
            h: bounds["h"].as_f64().unwrap_or(0.93) as f32,
        }
    })
}

/// Decide se o cursor está numa região interativa da janela.
/// Quando a HUD está ativa (painel, histórico, foco ou erro), toda a janela
/// aceita cliques. Em repouso (só o Nextrap), só a silhueta central captura
/// o cursor; os cantos transparentes deixam cliques passarem para o desktop.
pub fn point_in_interactive_zone(
    cursor_x: i32,
    cursor_y: i32,
    win_x: i32,
    win_y: i32,
    win_w: i32,
    win_h: i32,
    hud_active: bool,
) -> bool {
    if win_w <= 0 || win_h <= 0 {
        return false;
    }
    let rx = cursor_x - win_x;
    let ry = cursor_y - win_y;
    if rx < 0 || ry < 0 || rx >= win_w || ry >= win_h {
        return false;
    }
    if hud_active {
        return true;
    }
    let bounds = visible_bounds();
    let left = (win_w as f32 * bounds.x) as i32;
    let right = (win_w as f32 * (bounds.x + bounds.w)) as i32;
    let top = (win_h as f32 * bounds.y) as i32;
    let bottom = (win_h as f32 * (bounds.y + bounds.h)) as i32;
    rx >= left && rx <= right && ry >= top && ry <= bottom
}

#[tauri::command]
fn set_hud_active(active: bool, state: tauri::State<'_, AppState>) {
    state.hud_active.store(active, Ordering::Relaxed);
}

#[cfg(windows)]
mod cursor_poll {
    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetCursorPos(lp_point: *mut Point) -> i32;
    }

    pub fn cursor_pos() -> Option<(i32, i32)> {
        let mut pt = Point { x: 0, y: 0 };
        let ok = unsafe { GetCursorPos(&mut pt) };
        if ok != 0 { Some((pt.x, pt.y)) } else { None }
    }
}

fn toggle_window_visibility(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if window.is_visible().unwrap_or(false) {
            let _ = window.hide();
        } else {
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
}

fn spawn_click_through_watcher(app: tauri::AppHandle, hud_active: Arc<AtomicBool>) {
    #[cfg(windows)]
    std::thread::spawn(move || {
        let mut last_ignore = false;
        let mut last_hover = false;

        loop {
            std::thread::sleep(std::time::Duration::from_millis(40));

            let Some(window) = app.get_webview_window("main") else {
                continue;
            };
            if !window.is_visible().unwrap_or(false) {
                continue;
            }
            let (Ok(pos), Ok(size), Some((cx, cy))) = (
                window.outer_position(),
                window.outer_size(),
                cursor_poll::cursor_pos(),
            ) else {
                continue;
            };

            let active = hud_active.load(Ordering::Relaxed);
            let interactive = point_in_interactive_zone(
                cx,
                cy,
                pos.x,
                pos.y,
                size.width as i32,
                size.height as i32,
                active,
            );
            let ignore = !interactive;
            if ignore != last_ignore {
                let _ = window.set_ignore_cursor_events(ignore);
                last_ignore = ignore;
            }

            let in_window = cx >= pos.x
                && cy >= pos.y
                && cx < pos.x + size.width as i32
                && cy < pos.y + size.height as i32;
            let hover_now = if active { in_window } else { interactive };
            if hover_now != last_hover {
                let _ = window.emit("ia://hover", hover_now);
                last_hover = hover_now;
            }
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            crate::infra::log::log(&dir.join("logs"), "startup", "I.A iniciado");
            let toggle = MenuItem::with_id(app, "toggle", "Mostrar / Ocultar", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Sair", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&toggle, &quit])?;

            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("I.A — Nextrap")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "toggle" => toggle_window_visibility(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        toggle_window_visibility(tray.app_handle());
                    }
                })
                .build(app)?;
            let store = SqliteSettings::new(dir.join("settings.db"))
                .expect("não consegui abrir o banco de configurações");
            let settings = store.load().unwrap_or_default();
            let model = resolve_model(&settings, std::env::var("IA_MODEL").ok().as_deref());
            if settings.model != model {
                let mut updated = settings;
                updated.model = model.clone();
                if let Err(error) = store.save(&updated) {
                    crate::infra::log::log(
                        &dir.join("logs"),
                        "settings",
                        &format!("falha ao salvar modelo: {:?}", error),
                    );
                }
            }
            let provider = OllamaProvider::new(model);
            let conversation_store = Arc::new(
                SqliteConversation::new(dir.join("settings.db"))
                    .expect("não consegui abrir o histórico de conversa"),
            );
            let conversation = conversation_store.load().unwrap_or_default();
            let hud_active = Arc::new(AtomicBool::new(false));
            app.manage(AppState {
                store: Arc::new(store),
                provider: Arc::new(provider),
                conversation: Mutex::new(conversation),
                persona: Arc::new(JsonPersonaStore::new(dir.join("persona.json"))),
                hud_active: Arc::clone(&hud_active),
                conversation_store,
            });
            spawn_click_through_watcher(app.handle().clone(), hud_active);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::ping::ping,
            commands::persona::persona_get,
            commands::persona::persona_set,
            commands::chat::chat_send,
            commands::settings::settings_get,
            commands::chat::chat_send_stream,
            commands::settings::settings_set,
            commands::conversation::conversation_get,
            commands::conversation::conversation_clear,
            commands::file_access::file_pick,
            commands::file_access::file_read,
            set_hud_active
        ])
        .run(tauri::generate_context!())
        .expect("erro ao executar o Tauri");
}

#[cfg(test)]
mod tests {
    use super::point_in_interactive_zone;

    #[test]
    fn outside_window_is_never_interactive() {
        assert!(!point_in_interactive_zone(-10, 50, 0, 0, 420, 320, true));
        assert!(!point_in_interactive_zone(500, 50, 0, 0, 420, 320, true));
    }

    #[test]
    fn idle_clicks_pass_through_transparent_corners() {
        // Canto superior esquerdo vazio deve deixar o clique passar.
        assert!(!point_in_interactive_zone(20, 20, 0, 0, 420, 320, false));
        // Centro do Nextrap deve capturar o clique/hover.
        assert!(point_in_interactive_zone(210, 180, 0, 0, 420, 320, false));
    }

    #[test]
    fn manifest_bounds_drive_the_zone() {
        // y=26 (8% da altura) está dentro do visibleBounds do v0 (y=0.0361),
        // mas acima do antigo topo fixo de 12%.
        assert!(point_in_interactive_zone(210, 26, 0, 0, 420, 320, false));
        // x=42 (10% da largura) está fora do visibleBounds (x=0.269).
        assert!(!point_in_interactive_zone(42, 160, 0, 0, 420, 320, false));
    }

    #[test]
    fn title_bar_area_is_interactive_for_dragging() {
        // A barra de título tem ~28px de altura. Em repouso, o topo da
        // silhueta começa em ~7% (22px); a faixa 8–20px precisa capturar
        // o clique para que o arraste funcione.
        assert!(point_in_interactive_zone(210, 12, 0, 0, 420, 320, false));
    }

    #[test]
    fn active_hud_keeps_entire_window_interactive() {
        assert!(point_in_interactive_zone(12, 12, 0, 0, 420, 320, true));
    }
}
