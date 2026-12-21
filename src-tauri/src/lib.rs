use std::sync::Arc;
use tauri::Manager;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

pub mod application;
pub mod commands;
pub mod domain;
pub mod infra;
pub mod state;

use crate::domain::conversation::Conversation;
use crate::domain::settings::{SettingsStore, resolve_model};
use crate::infra::json_persona::JsonPersonaStore;
use crate::infra::ollama::OllamaProvider;
use crate::infra::sqlite_settings::SqliteSettings;
use crate::state::AppState;
use tokio::sync::Mutex;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            crate::infra::log::log(&dir.join("logs"), "startup", "I.A iniciado");
            let open = MenuItem::with_id(app, "open", "Abrir", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Sair", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &quit])?;

            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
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
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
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
            app.manage(AppState {
                store: Arc::new(store),
                provider: Arc::new(provider),
                conversation: Mutex::new(Conversation::default()),
                persona: Arc::new(JsonPersonaStore::new(dir.join("persona.json"))),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::ping::ping,
            commands::persona::persona_get,
            commands::persona::persona_set,
            commands::chat::chat_send,
            commands::settings::settings_get,
            commands::chat::chat_send_stream,
            commands::settings::settings_set
        ])
        .run(tauri::generate_context!())
        .expect("erro ao executar o Tauri");
}
