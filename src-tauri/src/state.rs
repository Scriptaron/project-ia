use crate::domain::conversation::Conversation;
use crate::domain::persona::PersonaStore;
use crate::domain::provider::AiProvider;
use crate::domain::settings::SettingsStore;
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct AppState {
    pub store: Arc<dyn SettingsStore>,
    pub provider: Arc<dyn AiProvider>,
    pub conversation: Mutex<Conversation>,
    pub persona: Arc<dyn PersonaStore>,
}
