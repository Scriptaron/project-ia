use crate::domain::conversation::Message;
use async_trait::async_trait;

#[derive(Debug)]
pub enum ProviderError {
    Network(String),
    Decode(String),
}

#[async_trait]
pub trait AiProvider: Send + Sync {
    async fn ask(&self, messages: &[Message]) -> Result<String, ProviderError>;
}
