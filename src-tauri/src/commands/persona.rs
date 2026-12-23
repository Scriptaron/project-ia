use crate::domain::persona::Persona;
use crate::domain::settings::StoreError;
use crate::state::AppState;

pub fn describe(error: StoreError) -> String {
    match error {
        StoreError::Io(msg) => format!("Não consegui ler ou salvar a persona: {}", msg),
        StoreError::Decode(msg) => format!("Manifesto de persona inválido: {}", msg),
    }
}

pub fn persona_get_impl(state: &AppState) -> Result<Persona, String> {
    state.persona.load().map_err(describe)
}

pub fn persona_set_impl(state: &AppState, persona: Persona) -> Result<(), String> {
    if persona.name.trim().is_empty() {
        return Err("O nome da persona não pode ficar vazio.".into());
    }
    state.persona.save(&persona).map_err(describe)
}

#[tauri::command]
pub fn persona_get(state: tauri::State<'_, AppState>) -> Result<Persona, String> {
    persona_get_impl(&state)
}

#[tauri::command]
pub fn persona_set(state: tauri::State<'_, AppState>, persona: Persona) -> Result<(), String> {
    persona_set_impl(&state, persona)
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
        async fn ask(
            &self,
            _messages: &[crate::domain::conversation::Message],
        ) -> Result<String, ProviderError> {
            Ok(String::new())
        }
    }

    struct FakePersonaStore {
        saved: Mutex<Persona>,
    }

    impl PersonaStore for FakePersonaStore {
        fn load(&self) -> Result<Persona, StoreError> {
            Ok(self.saved.lock().unwrap().clone())
        }

        fn save(&self, persona: &Persona) -> Result<(), StoreError> {
            *self.saved.lock().unwrap() = persona.clone();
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

    fn app_state(persona: Arc<dyn PersonaStore>) -> AppState {
        AppState {
            store: Arc::new(FakeSettingsStore),
            provider: Arc::new(NoopProvider),
            conversation: tokio::sync::Mutex::new(Conversation::default()),
            persona,
            hud_active: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            conversation_store: Arc::new(FakeConversationStore),
        }
    }

    #[test]
    fn persona_get_delegates_to_store() {
        let wanted = Persona {
            name: "Voz Local".into(),
            ..Persona::default()
        };
        let fake = Arc::new(FakePersonaStore {
            saved: Mutex::new(wanted.clone()),
        });
        let state = app_state(fake);

        assert_eq!(persona_get_impl(&state).unwrap(), wanted);
    }

    #[test]
    fn persona_set_rejects_empty_name() {
        let fake = Arc::new(FakePersonaStore {
            saved: Mutex::new(Persona::default()),
        });
        let state = app_state(fake);
        let invalid = Persona {
            name: "   ".into(),
            ..Persona::default()
        };

        assert!(persona_set_impl(&state, invalid).is_err());
        assert_eq!(persona_get_impl(&state).unwrap().name, "I.A");
    }
}
