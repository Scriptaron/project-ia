use regex::Regex;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn redact(message: &str) -> String {
    let key = Regex::new(r"sk-[A-Za-z0-9_-]{8,}").unwrap();
    let bearer = Regex::new(r"(Bearer\s+)[A-Za-z0-9._~+/=-]{8,}").unwrap();

    let masked_keys = key.replace_all(message, "[REDACTED]");
    bearer
        .replace_all(&masked_keys, "${1}[REDACTED]")
        .into_owned()
}

pub fn log(dir: &Path, scope: &str, message: &str) {
    if std::fs::create_dir_all(dir).is_err() {
        return;
    }

    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("ia.log"))
    {
        let line = format!("{} [{}] {}\n", seconds, scope, redact(message));
        let _ = file.write_all(line.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redact_hides_api_keys() {
        let line = "chave sk-abc123DEF456xyz na config";
        let out = redact(line);
        assert!(!out.contains("sk-abc123DEF456xyz"));
        assert!(out.contains("[REDACTED]"));
    }

    #[test]
    fn redact_hides_bearer_tokens() {
        let line = "Authorization: Bearer eyJhbGciOiJIUzI1NiJ9.payload";
        let out = redact(line);
        assert!(!out.contains("eyJhbGciOiJIUzI1NiJ9.payload"));
        assert!(out.contains("Bearer"));
    }
}
