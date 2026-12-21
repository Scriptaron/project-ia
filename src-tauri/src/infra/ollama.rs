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
    message: Option<ResponseMessage>,
    error: Option<String>,
}

#[derive(Deserialize)]
struct ErrorEnvelope {
    error: Option<String>,
}

fn http_error(status: u16, body: &str) -> ProviderError {
    let detail = serde_json::from_str::<ErrorEnvelope>(body)
        .ok()
        .and_then(|parsed| parsed.error)
        .unwrap_or_else(|| body.trim().to_string());
    ProviderError::Server(format!("HTTP {}: {}", status, detail))
}

async fn ensure_success(response: reqwest::Response) -> Result<reqwest::Response, ProviderError> {
    if response.status().is_success() {
        return Ok(response);
    }
    let status = response.status().as_u16();
    let body = response.text().await.unwrap_or_default();
    Err(http_error(status, &body))
}

#[derive(Deserialize)]
struct StreamMessage {
    content: Option<String>,
}

#[derive(Deserialize)]
struct StreamChunk {
    message: Option<StreamMessage>,
    error: Option<String>,
}

pub fn parse_stream_line(line: &str) -> Result<Option<String>, ProviderError> {
    if line.is_empty() {
        return Ok(None);
    }
    let parsed: StreamChunk =
        serde_json::from_str(line).map_err(|e| ProviderError::Decode(e.to_string()))?;

    if let Some(error) = parsed.error {
        return Err(ProviderError::Decode(error));
    }

    Ok(parsed
        .message
        .and_then(|m| m.content)
        .filter(|content| !content.is_empty()))
}

pub fn parse_reply(body: &str) -> Result<String, ProviderError> {
    let parsed: ChatResponse =
        serde_json::from_str(body).map_err(|e| ProviderError::Decode(e.to_string()))?;

    if let Some(error) = parsed.error {
        return Err(ProviderError::Decode(error));
    }

    parsed
        .message
        .map(|m| m.content)
        .ok_or_else(|| ProviderError::Decode("resposta sem conteúdo".into()))
}

fn role_name(role: &Role) -> &'static str {
    match role {
        Role::System => "system",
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
            .map_err(|e| ProviderError::Network(e.to_string()))?;
        let response = ensure_success(response).await?;

        let text = response
            .text()
            .await
            .map_err(|e| ProviderError::Network(e.to_string()))?;

        parse_reply(&text)
    }
    async fn ask_stream(
        &self,
        messages: &[Message],
        on_token: &mut (dyn FnMut(String) + Send),
    ) -> Result<(), ProviderError> {
        let body = ChatRequest {
            model: &self.model,
            messages: messages
                .iter()
                .map(|m| RequestMessage {
                    role: role_name(&m.role),
                    content: &m.content,
                })
                .collect(),
            stream: true,
        };

        let response = self
            .client
            .post(&self.endpoint)
            .json(&body)
            .send()
            .await
            .map_err(|e| ProviderError::Network(e.to_string()))?;
        let mut response = ensure_success(response).await?;

        let mut buffer = String::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|e| ProviderError::Network(e.to_string()))?
        {
            buffer.push_str(&String::from_utf8_lossy(&chunk));
            while let Some(pos) = buffer.find('\n') {
                let line: String = buffer.drain(..=pos).collect();
                if let Some(token) = parse_stream_line(line.trim())? {
                    on_token(token);
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn http_404_with_model_error_becomes_server_error() {
        let error = http_error(404, r#"{"error":"model 'llama3.2' not found"}"#);
        assert!(matches!(
            error,
            ProviderError::Server(msg) if msg == "HTTP 404: model 'llama3.2' not found"
        ));
    }

    #[test]
    fn http_error_without_json_uses_raw_body() {
        let error = http_error(500, "interna quebrou");
        assert!(matches!(
            error,
            ProviderError::Server(msg) if msg == "HTTP 500: interna quebrou"
        ));
    }

    #[test]
    fn parse_reply_reports_server_error() {
        let body = r#"{"error":"model not found"}"#;
        let error = parse_reply(body).unwrap_err();
        assert!(matches!(error, ProviderError::Decode(msg) if msg == "model not found"));
    }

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

    #[test]
    fn role_name_system_is_system() {
        assert_eq!(role_name(&Role::System), "system");
    }

    #[test]
    fn parse_stream_line_extracts_token() {
        let line = r#"{"message":{"role":"assistant","content":"Olá"},"done":false}"#;
        assert_eq!(parse_stream_line(line).unwrap(), Some("Olá".into()));
    }

    #[test]
    fn parse_stream_line_ignores_final_empty_chunk() {
        let line = r#"{"message":{"role":"assistant","content":""},"done":true}"#;
        assert_eq!(parse_stream_line(line).unwrap(), None);
    }

    #[test]
    fn parse_stream_line_reports_server_error() {
        let line = r#"{"error":"model not found"}"#;
        assert!(matches!(
            parse_stream_line(line).unwrap_err(),
            ProviderError::Decode(msg) if msg == "model not found"
        ));
    }

    #[test]
    fn parse_stream_line_rejects_malformed_line() {
        assert!(matches!(
            parse_stream_line("{").unwrap_err(),
            ProviderError::Decode(_)
        ));
    }
}
