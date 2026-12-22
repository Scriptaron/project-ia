use crate::application::conversation::{send_message, send_message_stream};
use crate::commands::conversation::{record_reply, record_user};
use crate::domain::conversation::{Conversation, ConversationStore};
use crate::domain::provider::{AiProvider, ProviderError};
use crate::state::AppState;
use tauri::ipc::Channel;

fn describe(error: ProviderError) -> String {
    match error {
        ProviderError::Network(msg) => format!("Sem conexão com o modelo local: {}", msg),
        ProviderError::Decode(msg) => format!("Resposta inesperada do modelo: {}", msg),
        ProviderError::Server(msg) => format!("Erro do modelo local: {}", msg),
    }
}

fn describe_persona_error(error: crate::domain::settings::StoreError) -> String {
    crate::commands::persona::describe(error)
}

fn system_from_instructions(instructions: &str) -> Option<&str> {
    let trimmed = instructions.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

pub async fn chat_send_impl(
    provider: &dyn AiProvider,
    conversation: &mut Conversation,
    text: &str,
    system: Option<&str>,
) -> Result<String, String> {
    send_message(provider, conversation, text, system)
        .await
        .map_err(describe)
}

async fn send_and_persist(
    provider: &dyn AiProvider,
    conversation: &mut Conversation,
    store: &dyn ConversationStore,
    text: &str,
    system: Option<&str>,
) -> Result<String, String> {
    record_user(store, text)?;
    let reply = chat_send_impl(provider, conversation, text, system).await?;
    if let Err(error) = record_reply(store, &reply) {
        eprintln!("[conversation] falha ao salvar resposta: {}", error);
    }
    Ok(reply)
}

async fn stream_and_persist(
    provider: &dyn AiProvider,
    conversation: &mut Conversation,
    store: &dyn ConversationStore,
    text: &str,
    system: Option<&str>,
    on_token: &mut (dyn FnMut(String) + Send),
) -> Result<String, String> {
    record_user(store, text)?;
    let reply = send_message_stream(provider, conversation, text, system, on_token)
        .await
        .map_err(describe)?;
    if let Err(error) = record_reply(store, &reply) {
        eprintln!("[conversation] falha ao salvar resposta: {}", error);
    }
    Ok(reply)
}

#[tauri::command]
pub async fn chat_send(state: tauri::State<'_, AppState>, text: String) -> Result<String, String> {
    let system_owned = match state.persona.load() {
        Ok(persona) => system_from_instructions(&persona.instructions).map(str::to_string),
        Err(error) => {
            eprintln!("[persona] {}", describe_persona_error(error));
            None
        }
    };
    let system = system_owned.as_deref();
    let mut conversation = state.conversation.lock().await;
    send_and_persist(
        state.provider.as_ref(),
        &mut conversation,
        state.conversation_store.as_ref(),
        &text,
        system,
    )
    .await
}

#[tauri::command]
pub async fn chat_send_stream(
    state: tauri::State<'_, AppState>,
    text: String,
    on_event: Channel<String>,
) -> Result<String, String> {
    let system_owned = match state.persona.load() {
        Ok(persona) => system_from_instructions(&persona.instructions).map(str::to_string),
        Err(error) => {
            eprintln!("[persona] {}", describe_persona_error(error));
            None
        }
    };
    let system = system_owned.as_deref();
    let mut conversation = state.conversation.lock().await;
    stream_and_persist(
        state.provider.as_ref(),
        &mut conversation,
        state.conversation_store.as_ref(),
        &text,
        system,
        &mut |token| {
            let _ = on_event.send(token);
        },
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::conversation::{Message, Role};
    use crate::domain::provider::ProviderError;
    use crate::domain::settings::StoreError;
    use async_trait::async_trait;
    use std::sync::Mutex;

    struct FakeStore {
        saved: Mutex<Vec<Message>>,
        fail_assistant: bool,
    }

    impl FakeStore {
        fn new(fail_assistant: bool) -> Self {
            Self {
                saved: Mutex::new(Vec::new()),
                fail_assistant,
            }
        }
    }

    impl ConversationStore for FakeStore {
        fn load(&self) -> Result<Conversation, StoreError> {
            Ok(Conversation::from_messages(
                self.saved.lock().unwrap().clone(),
            ))
        }

        fn append(&self, message: &Message) -> Result<(), StoreError> {
            if self.fail_assistant && message.role == crate::domain::conversation::Role::Assistant {
                return Err(StoreError::Io("disco cheio".into()));
            }
            self.saved.lock().unwrap().push(message.clone());
            Ok(())
        }

        fn clear(&self) -> Result<(), StoreError> {
            self.saved.lock().unwrap().clear();
            Ok(())
        }
    }

    struct FakeProvider {
        reply: String,
    }

    #[async_trait]
    impl AiProvider for FakeProvider {
        async fn ask(&self, _messages: &[Message]) -> Result<String, ProviderError> {
            Ok(self.reply.clone())
        }
    }

    struct FailingProvider;

    #[async_trait]
    impl AiProvider for FailingProvider {
        async fn ask(&self, _messages: &[Message]) -> Result<String, ProviderError> {
            Err(ProviderError::Network("sem conexão".into()))
        }
    }

    #[tokio::test]
    async fn chat_returns_reply_and_keeps_history() {
        let provider = FakeProvider { reply: "oi".into() };
        let mut conversation = Conversation::default();

        let reply = chat_send_impl(&provider, &mut conversation, "olá", None)
            .await
            .unwrap();

        assert_eq!(reply, "oi");
        let messages = conversation.messages();
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].role, Role::User);
        assert_eq!(messages[1].role, Role::Assistant);
    }

    #[tokio::test]
    async fn chat_translates_provider_error() {
        let mut conversation = Conversation::default();

        let error = chat_send_impl(&FailingProvider, &mut conversation, "olá", None)
            .await
            .unwrap_err();

        assert!(error.contains("Sem conexão"));
        assert_eq!(conversation.messages().len(), 1);
    }

    #[test]
    fn persona_load_error_is_readable() {
        assert_eq!(
            describe_persona_error(crate::domain::settings::StoreError::Decode("x".into())),
            "Manifesto de persona inválido: x"
        );
    }

    #[test]
    fn blank_instructions_send_no_system_message() {
        assert_eq!(system_from_instructions("   "), None);
        assert_eq!(system_from_instructions(" regra "), Some("regra"));
    }

    #[tokio::test]
    async fn failing_provider_persists_only_user_message() {
        let store = FakeStore::new(false);
        let mut conversation = Conversation::default();

        let error = send_and_persist(&FailingProvider, &mut conversation, &store, "olá", None)
            .await
            .unwrap_err();

        assert!(error.contains("Sem conexão"));
        let messages = store.load().unwrap().messages().to_vec();
        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0].content, "olá");
    }

    #[tokio::test]
    async fn reply_persist_failure_does_not_fail_the_turn() {
        let store = FakeStore::new(true);
        let mut conversation = Conversation::default();

        let reply = send_and_persist(
            &FakeProvider { reply: "oi".into() },
            &mut conversation,
            &store,
            "olá",
            None,
        )
        .await
        .unwrap();

        assert_eq!(reply, "oi");
        assert_eq!(store.load().unwrap().messages().len(), 1);
    }

    #[test]
    fn decode_error_becomes_readable_text() {
        let error = describe(ProviderError::Decode("model not found".into()));
        assert!(error.contains("model not found"));
    }

    #[test]
    fn server_error_becomes_readable_text() {
        let error = describe(ProviderError::Server(
            "HTTP 404: model 'llama3.2' not found".into(),
        ));
        assert!(error.contains("Erro do modelo local"));
        assert!(error.contains("llama3.2"));
    }
}
