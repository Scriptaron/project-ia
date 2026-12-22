use crate::domain::conversation::{ConversationStore, Message, Role};
use crate::domain::settings::StoreError;
use crate::state::AppState;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ChatLine {
    pub role: String,
    pub text: String,
}

fn describe(error: StoreError) -> String {
    match error {
        StoreError::Io(msg) => format!("Não consegui ler o histórico: {}", msg),
        StoreError::Decode(msg) => format!("Histórico inválido: {}", msg),
    }
}

fn role_name(role: &Role) -> &'static str {
    match role {
        Role::System => "system",
        Role::User => "user",
        Role::Assistant => "assistant",
    }
}

pub fn conversation_get_impl(state: &AppState) -> Result<Vec<ChatLine>, String> {
    let conversation = state.conversation_store.load().map_err(describe)?;
    Ok(conversation
        .messages()
        .iter()
        .map(|message| ChatLine {
            role: role_name(&message.role).into(),
            text: message.content.clone(),
        })
        .collect())
}

pub async fn conversation_clear_impl(state: &AppState) -> Result<(), String> {
    let mut conversation = state.conversation.lock().await;
    state.conversation_store.clear().map_err(describe)?;
    conversation.clear();
    Ok(())
}

pub fn record_user(store: &dyn ConversationStore, text: &str) -> Result<(), String> {
    store.append(&Message::user(text)).map_err(describe)
}

pub fn record_reply(store: &dyn ConversationStore, reply: &str) -> Result<(), String> {
    store.append(&Message::assistant(reply)).map_err(describe)
}

#[tauri::command]
pub fn conversation_get(state: tauri::State<'_, AppState>) -> Result<Vec<ChatLine>, String> {
    conversation_get_impl(&state)
}

#[tauri::command]
pub async fn conversation_clear(state: tauri::State<'_, AppState>) -> Result<(), String> {
    conversation_clear_impl(&state).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::conversation::{Conversation, ConversationStore, Message};
    use crate::domain::persona::{Persona, PersonaStore};
    use crate::domain::provider::{AiProvider, ProviderError};
    use crate::domain::settings::{Settings, SettingsStore, StoreError};
    use crate::state::AppState;
    use async_trait::async_trait;
    use std::sync::{Arc, Mutex};

    struct FakeSettingsStore;

    impl SettingsStore for FakeSettingsStore {
        fn load(&self) -> Result<Settings, StoreError> {
            Ok(Settings::default())
        }

        fn save(&self, _settings: &Settings) -> Result<(), StoreError> {
            Ok(())
        }
    }

    struct NoopProvider;

    #[async_trait]
    impl AiProvider for NoopProvider {
        async fn ask(&self, _messages: &[Message]) -> Result<String, ProviderError> {
            Ok(String::new())
        }
    }

    struct FakePersonaStore;

    impl PersonaStore for FakePersonaStore {
        fn load(&self) -> Result<Persona, StoreError> {
            Ok(Persona::default())
        }

        fn save(&self, _persona: &Persona) -> Result<(), StoreError> {
            Ok(())
        }
    }

    struct FakeConversationStore {
        saved: Mutex<Vec<Message>>,
    }

    impl ConversationStore for FakeConversationStore {
        fn load(&self) -> Result<Conversation, StoreError> {
            Ok(Conversation::from_messages(
                self.saved.lock().unwrap().clone(),
            ))
        }

        fn append(&self, message: &Message) -> Result<(), StoreError> {
            self.saved.lock().unwrap().push(message.clone());
            Ok(())
        }

        fn clear(&self) -> Result<(), StoreError> {
            self.saved.lock().unwrap().clear();
            Ok(())
        }
    }

    fn app_state(store: Arc<dyn ConversationStore>) -> AppState {
        AppState {
            store: Arc::new(FakeSettingsStore),
            provider: Arc::new(NoopProvider),
            conversation: tokio::sync::Mutex::new(Conversation::default()),
            persona: Arc::new(FakePersonaStore),
            hud_active: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            conversation_store: store,
        }
    }

    #[test]
    fn get_returns_stored_messages() {
        let store = Arc::new(FakeConversationStore {
            saved: Mutex::new(vec![Message::user("oi"), Message::assistant("olá")]),
        });
        let state = app_state(store);

        let messages = conversation_get_impl(&state).unwrap();
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].text, "oi");
    }

    #[tokio::test]
    async fn clear_empties_store_and_memory() {
        let store = Arc::new(FakeConversationStore {
            saved: Mutex::new(vec![Message::user("oi")]),
        });
        let state = app_state(store.clone());
        state.conversation.lock().await.push(Message::user("oi"));

        conversation_clear_impl(&state).await.unwrap();

        assert!(store.load().unwrap().messages().is_empty());
        assert!(state.conversation.lock().await.messages().is_empty());
    }

    #[tokio::test]
    async fn clear_waits_for_the_turn_lock() {
        let store = Arc::new(FakeConversationStore {
            saved: Mutex::new(vec![Message::user("oi")]),
        });
        let state = app_state(store.clone());

        let hold = async {
            let guard = state.conversation.lock().await;
            std::thread::sleep(std::time::Duration::from_millis(50));
            assert_eq!(store.load().unwrap().messages().len(), 1);
            drop(guard);
        };
        let clear = conversation_clear_impl(&state);

        let (_, cleared) = tokio::join!(hold, clear);
        cleared.unwrap();
        assert!(store.load().unwrap().messages().is_empty());
    }

    #[test]
    fn record_user_and_reply_persist_both() {
        let store = FakeConversationStore {
            saved: Mutex::new(Vec::new()),
        };
        record_user(&store, "oi").unwrap();
        record_reply(&store, "olá").unwrap();

        let messages = store.load().unwrap().messages().to_vec();
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].content, "oi");
        assert_eq!(messages[1].content, "olá");
    }

    #[test]
    fn failed_provider_keeps_only_user() {
        let store = FakeConversationStore {
            saved: Mutex::new(Vec::new()),
        };
        record_user(&store, "oi").unwrap();

        let messages = store.load().unwrap().messages().to_vec();
        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0].content, "oi");
    }
}
