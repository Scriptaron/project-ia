use crate::domain::conversation::{Conversation, ConversationStore};
use crate::domain::persona::PersonaStore;
use crate::domain::provider::AiProvider;
use crate::domain::settings::SettingsStore;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use tokio::sync::Mutex;

pub struct AppState {
    pub store: Arc<dyn SettingsStore>,
    pub provider: Arc<dyn AiProvider>,
    pub conversation: Mutex<Conversation>,
    pub conversation_store: Arc<dyn ConversationStore>,
    pub persona: Arc<dyn PersonaStore>,
    pub hud_active: Arc<AtomicBool>,
}
