use std::sync::Arc;
use crate::domain::settings::SettingsStore;

pub struct AppState {
    pub store: Arc<dyn SettingsStore>,
}