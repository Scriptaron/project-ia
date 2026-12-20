use crate::domain::conversation::Message;
use async_trait::async_trait;

#[derive(Debug)]
pub enum ProviderError {
    Network(String),
    Decode(String),
    Server(String),
}

#[async_trait]
pub trait AiProvider: Send + Sync {
    async fn ask(&self, messages: &[Message]) -> Result<String, ProviderError>;

    async fn ask_stream(
        &self,
        messages: &[Message],
        on_token: &mut (dyn FnMut(String) + Send),
    ) -> Result<(), ProviderError> {
        let reply = self.ask(messages).await?;
        on_token(reply);
        Ok(())
    }
}
