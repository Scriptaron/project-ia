use crate::application::conversation::{send_message, send_message_stream};
use crate::domain::conversation::Conversation;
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

pub async fn chat_send_impl(
    provider: &dyn AiProvider,
    conversation: &mut Conversation,
    text: &str,
) -> Result<String, String> {
    send_message(provider, conversation, text)
        .await
        .map_err(describe)
}

#[tauri::command]
pub async fn chat_send(state: tauri::State<'_, AppState>, text: String) -> Result<String, String> {
    let mut conversation = state.conversation.lock().await;
    chat_send_impl(state.provider.as_ref(), &mut conversation, &text).await
}

#[tauri::command]
pub async fn chat_send_stream(
    state: tauri::State<'_, AppState>,
    text: String,
    on_event: Channel<String>,
) -> Result<String, String> {
    let mut conversation = state.conversation.lock().await;
    send_message_stream(
        state.provider.as_ref(),
        &mut conversation,
        &text,
        &mut |token| {
            let _ = on_event.send(token);
        },
    )
    .await
    .map_err(describe)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::conversation::{Message, Role};
    use crate::domain::provider::ProviderError;
    use async_trait::async_trait;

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

        let reply = chat_send_impl(&provider, &mut conversation, "olá")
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

        let error = chat_send_impl(&FailingProvider, &mut conversation, "olá")
            .await
            .unwrap_err();

        assert!(error.contains("Sem conexão"));
        assert_eq!(conversation.messages().len(), 1);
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
