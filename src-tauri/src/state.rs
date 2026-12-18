use crate::domain::settings::SettingsStore;
use std::sync::Arc;

pub struct AppState {
    pub store: Arc<dyn SettingsStore>,
}
