use crate::domain::settings::{Settings, StoreError};
use crate::state::AppState;

fn describe(error: StoreError) -> String {
    match error {
        StoreError::Io(msg) => format!("Não consegui ler ou salvar: {}", msg),
        StoreError::Decode(msg) => format!("Configuração inválida: {}", msg),
    }
}

pub fn settings_get_impl(state: &AppState) -> Result<Settings, String> {
    state.store.load().map_err(describe)
}

pub fn settings_set_impl(state: &AppState, settings: Settings) -> Result<(), String> {
    state.store.save(&settings).map_err(describe)
}

#[tauri::command]
pub fn settings_get(state: tauri::State<'_, AppState>) -> Result<Settings, String> {
    settings_get_impl(&state)
}

#[tauri::command]
pub fn settings_set(state: tauri::State<'_, AppState>, settings: Settings) -> Result<(), String> {
    settings_set_impl(&state, settings)
}

#[cfg(test)]
mod tests {
    use super::{settings_get_impl, settings_set_impl};
    use crate::domain::conversation::{Conversation, ConversationStore, Message};
    use crate::domain::persona::{Persona, PersonaStore};
    use crate::domain::provider::{AiProvider, ProviderError};
    use crate::domain::settings::{Settings, SettingsStore, StoreError};
    use crate::state::AppState;
    use async_trait::async_trait;
    use std::sync::{Arc, Mutex};
    use tokio::sync::Mutex as AsyncMutex;

    struct FakePersonaStore;

    impl PersonaStore for FakePersonaStore {
        fn load(&self) -> Result<Persona, StoreError> {
            Ok(Persona::default())
        }

        fn save(&self, _persona: &Persona) -> Result<(), StoreError> {
            Ok(())
        }
    }

    struct FakeConversationStore;

    impl ConversationStore for FakeConversationStore {
        fn load(&self) -> Result<Conversation, StoreError> {
            Ok(Conversation::default())
        }

        fn append(&self, _message: &Message) -> Result<(), StoreError> {
            Ok(())
        }

        fn clear(&self) -> Result<(), StoreError> {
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

    struct FakeStore {
        saved: Mutex<Settings>,
    }

    impl SettingsStore for FakeStore {
        fn load(&self) -> Result<Settings, StoreError> {
            Ok(self.saved.lock().unwrap().clone())
        }

        fn save(&self, settings: &Settings) -> Result<(), StoreError> {
            *self.saved.lock().unwrap() = settings.clone();
            Ok(())
        }
    }

    struct FailingStore;

    impl SettingsStore for FailingStore {
        fn load(&self) -> Result<Settings, StoreError> {
            Err(StoreError::Io("disco indisponível".into()))
        }

        fn save(&self, _settings: &Settings) -> Result<(), StoreError> {
            Err(StoreError::Decode("json inválido".into()))
        }
    }

    fn app_state(store: Arc<dyn SettingsStore>) -> AppState {
        AppState {
            store,
            provider: Arc::new(NoopProvider),
            conversation: AsyncMutex::new(Conversation::default()),
            persona: Arc::new(FakePersonaStore),
            hud_active: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            conversation_store: Arc::new(FakeConversationStore),
        }
    }

    #[test]
    fn settings_get_delegates_to_store() {
        let wanted = Settings {
            always_on_top: false,
            start_minimized: true,
            model: "qwen2.5:0.5b".into(),
        };
        let fake = Arc::new(FakeStore {
            saved: Mutex::new(wanted.clone()),
        });
        let state = app_state(fake);

        let got = settings_get_impl(&state).unwrap();
        assert_eq!(got, wanted);
    }

    #[test]
    fn settings_set_delegates_to_store() {
        let fake = Arc::new(FakeStore {
            saved: Mutex::new(Settings::default()),
        });
        let state = app_state(fake.clone());

        let wanted = Settings {
            always_on_top: false,
            start_minimized: true,
            model: "qwen2.5:0.5b".into(),
        };
        settings_set_impl(&state, wanted.clone()).unwrap();

        assert_eq!(fake.load().unwrap(), wanted);
    }

    #[test]
    fn store_error_becomes_string() {
        let state = app_state(Arc::new(FailingStore));
        let error = settings_get_impl(&state).unwrap_err();
        assert!(error.contains("Não consegui ler"));
    }
}
