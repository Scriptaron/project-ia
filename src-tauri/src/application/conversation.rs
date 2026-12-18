use crate::domain::conversation::{Conversation, Message};
use crate::domain::provider::{AiProvider, ProviderError};

pub async fn send_message<P: AiProvider + ?Sized>(
    provider: &P,
    conversation: &mut Conversation,
    text: &str,
) -> Result<String, ProviderError> {
    conversation.push(Message::user(text));
    let reply = provider.ask(conversation.messages()).await?;
    conversation.push(Message::assistant(&reply));
    Ok(reply)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::conversation::{Message, Role};
    use crate::domain::provider::{AiProvider, ProviderError};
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
    async fn send_message_appends_both_sides() {
        let provider = FakeProvider {
            reply: "oi, tudo bem?".into(),
        };
        let mut conversation = Conversation::default();

        let reply = send_message(&provider, &mut conversation, "olá")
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

        let error = send_message(&FailingProvider, &mut conversation, "olá")
            .await
            .unwrap_err();

        assert!(matches!(error, ProviderError::Network(_)));
        assert_eq!(conversation.messages().len(), 1);
    }
}
