use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

use crate::domain::conversation::{Message, Role};
use crate::domain::provider::{AiProvider, ProviderError};

#[derive(Serialize)]
struct RequestMessage<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: Vec<RequestMessage<'a>>,
    stream: bool,
}

#[derive(Deserialize)]
struct ResponseMessage {
    content: String,
}

#[derive(Deserialize)]
struct ChatResponse {
    message: ResponseMessage,
}

pub fn parse_reply(body: &str) -> Result<String, ProviderError> {
    let parsed: ChatResponse =
        serde_json::from_str(body).map_err(|e| ProviderError::Decode(e.to_string()))?;
    Ok(parsed.message.content)
}

fn role_name(role: &Role) -> &'static str {
    match role {
        Role::User => "user",
        Role::Assistant => "assistant",
    }
}

pub struct OllamaProvider {
    model: String,
    endpoint: String,
    client: Client,
}

impl OllamaProvider {
    pub fn new(model: impl Into<String>) -> Self {
        Self {
            model: model.into(),
            endpoint: "http://127.0.0.1:11434/api/chat".into(),
            client: Client::builder()
                .timeout(Duration::from_secs(30))
                .build()
                .expect("não consegui criar o cliente HTTP"),
        }
    }
}

#[async_trait]
impl AiProvider for OllamaProvider {
    async fn ask(&self, messages: &[Message]) -> Result<String, ProviderError> {
        let body = ChatRequest {
            model: &self.model,
            messages: messages
                .iter()
                .map(|m| RequestMessage {
                    role: role_name(&m.role),
                    content: &m.content,
                })
                .collect(),
            stream: false,
        };

        let response = self
            .client
            .post(&self.endpoint)
            .json(&body)
            .send()
            .await
            .map_err(|e| ProviderError::Network(e.to_string()))?
            .error_for_status()
            .map_err(|e| ProviderError::Network(e.to_string()))?;

        let text = response
            .text()
            .await
            .map_err(|e| ProviderError::Network(e.to_string()))?;

        parse_reply(&text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_reply_extracts_content() {
        let body = r#"{"message":{"role":"assistant","content":"oi, tudo bem?"},"done":true}"#;
        assert_eq!(parse_reply(body).unwrap(), "oi, tudo bem?");
    }

    #[test]
    fn parse_reply_rejects_malformed_json() {
        assert!(matches!(
            parse_reply("{").unwrap_err(),
            ProviderError::Decode(_)
        ));
    }

    #[test]
    fn parse_reply_rejects_missing_content() {
        let body = r#"{"message":{"role":"assistant"},"done":true}"#;
        assert!(matches!(
            parse_reply(body).unwrap_err(),
            ProviderError::Decode(_)
        ));
    }
}
