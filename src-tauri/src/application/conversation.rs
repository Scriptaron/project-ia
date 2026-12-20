use crate::domain::conversation::{Conversation, Message};
use crate::domain::provider::{AiProvider, ProviderError};

fn history_with_system(conversation: &Conversation, system: Option<&str>) -> Vec<Message> {
    let mut messages = Vec::new();
    if let Some(instructions) = system {
        messages.push(Message::system(instructions));
    }
    messages.extend_from_slice(conversation.messages());
    messages
}

pub async fn send_message<P: AiProvider + ?Sized>(
    provider: &P,
    conversation: &mut Conversation,
    text: &str,
    system: Option<&str>,
) -> Result<String, ProviderError> {
    conversation.push(Message::user(text));
    let history = history_with_system(conversation, system);
    let reply = provider.ask(&history).await?;
    conversation.push(Message::assistant(&reply));
    Ok(reply)
}

pub async fn send_message_stream<P: AiProvider + ?Sized>(
    provider: &P,
    conversation: &mut Conversation,
    text: &str,
    system: Option<&str>,
    on_token: &mut (dyn FnMut(String) + Send),
) -> Result<String, ProviderError> {
    conversation.push(Message::user(text));
    let history = history_with_system(conversation, system);
    let mut reply = String::new();
    provider
        .ask_stream(&history, &mut |token| {
            reply.push_str(&token);
            on_token(token);
        })
        .await?;
    conversation.push(Message::assistant(&reply));
    Ok(reply)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::conversation::{Message, Role};
    use crate::domain::provider::{AiProvider, ProviderError};
    use async_trait::async_trait;
    use std::sync::Mutex;

    struct RecordingProvider {
        messages: Mutex<Vec<Message>>,
    }

    #[async_trait]
    impl AiProvider for RecordingProvider {
        async fn ask(&self, messages: &[Message]) -> Result<String, ProviderError> {
            *self.messages.lock().unwrap() = messages.to_vec();
            Ok("ok".into())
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

    struct ChunkedProvider;

    #[async_trait]
    impl AiProvider for ChunkedProvider {
        async fn ask(&self, _messages: &[Message]) -> Result<String, ProviderError> {
            Ok("oi mundo".into())
        }

        async fn ask_stream(
            &self,
            _messages: &[Message],
            on_token: &mut (dyn FnMut(String) + Send),
        ) -> Result<(), ProviderError> {
            on_token("oi".into());
            on_token(" mundo".into());
            Ok(())
        }
    }

    #[tokio::test]
    async fn system_message_is_first_in_history() {
        let provider = RecordingProvider {
            messages: Mutex::new(Vec::new()),
        };
        let mut conversation = Conversation::default();

        send_message(&provider, &mut conversation, "olá", Some("regra"))
            .await
            .unwrap();

        let seen = provider.messages.lock().unwrap();
        assert_eq!(seen[0].role, Role::System);
        assert_eq!(seen[0].content, "regra");
    }

    #[tokio::test]
    async fn system_message_is_not_stored_in_conversation() {
        let provider = RecordingProvider {
            messages: Mutex::new(Vec::new()),
        };
        let mut conversation = Conversation::default();

        send_message(&provider, &mut conversation, "olá", Some("regra"))
            .await
            .unwrap();

        assert_eq!(conversation.messages().len(), 2);
        assert!(
            conversation
                .messages()
                .iter()
                .all(|message| message.role != Role::System)
        );
    }

    #[tokio::test]
    async fn send_message_appends_both_sides() {
        let provider = FakeProvider {
            reply: "oi, tudo bem?".into(),
        };
        let mut conversation = Conversation::default();

        let reply = send_message(&provider, &mut conversation, "olá", None)
            .await
            .unwrap();

        assert_eq!(reply, "oi, tudo bem?");
        let messages = conversation.messages();
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].role, Role::User);
        assert_eq!(messages[1].role, Role::Assistant);
    }

    #[tokio::test]
    async fn provider_error_leaves_user_message_only() {
        let mut conversation = Conversation::default();

        let error = send_message(&FailingProvider, &mut conversation, "olá", None)
            .await
            .unwrap_err();

        assert!(matches!(error, ProviderError::Network(_)));
        assert_eq!(conversation.messages().len(), 1);
    }

    #[tokio::test]
    async fn stream_accumulates_tokens_and_keeps_history() {
        let mut conversation = Conversation::default();
        let mut tokens = Vec::new();

        let reply = send_message_stream(
            &ChunkedProvider,
            &mut conversation,
            "olá",
            None,
            &mut |t| tokens.push(t),
        )
        .await
        .unwrap();

        assert_eq!(reply, "oi mundo");
        assert_eq!(tokens, vec!["oi", " mundo"]);
        assert_eq!(conversation.messages().len(), 2);
    }

    #[tokio::test]
    async fn stream_error_leaves_user_message_only() {
        let mut conversation = Conversation::default();

        let error = send_message_stream(
            &FailingProvider,
            &mut conversation,
            "olá",
            None,
            &mut |_| {},
        )
        .await
        .unwrap_err();

        assert!(matches!(error, ProviderError::Network(_)));
        assert_eq!(conversation.messages().len(), 1);
    }
}
