use std::sync::Arc;
use tauri::Manager;

pub mod commands;
pub mod domain;
pub mod infra;
pub mod state;

use crate::infra::sqlite_settings::SqliteSettings;
use crate::state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            crate::infra::log::log(&dir.join("logs"), "startup", "I.A iniciado");
            let store = SqliteSettings::new(dir.join("settings.db"))
                .expect("não consegui abrir o banco de configurações");
            app.manage(AppState { store: Arc::new(store) });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::ping::ping,
            commands::settings::settings_get,
            commands::settings::settings_set
        ])
        .run(tauri::generate_context!())
        .expect("erro ao executar o Tauri");
}
