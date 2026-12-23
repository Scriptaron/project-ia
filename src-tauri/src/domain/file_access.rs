use std::path::Path;

pub const MAX_FILE_BYTES: u64 = 256 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileError {
    TooLarge,
    SensitiveName,
    InvalidPath,
}

const BLOCKED_EXACT: &[&str] = &[".env", "id_rsa", "id_ed25519"];
const BLOCKED_PREFIX: &[&str] = &["credentials"];
const BLOCKED_EXT: &[&str] = &["key", "pem", "p12", "pfx"];

pub fn validate_file(path: &Path, size: u64) -> Result<(), FileError> {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or(FileError::InvalidPath)?;

    let lower = name.to_lowercase();
    if BLOCKED_EXACT.iter().any(|blocked| lower == *blocked)
        || BLOCKED_PREFIX
            .iter()
            .any(|prefix| lower.starts_with(prefix))
        || path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| BLOCKED_EXT.contains(&ext.to_lowercase().as_str()))
            .unwrap_or(false)
    {
        return Err(FileError::SensitiveName);
    }

    if size > MAX_FILE_BYTES {
        return Err(FileError::TooLarge);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_file_is_allowed() {
        assert_eq!(
            validate_file(Path::new("C:/Users/aaron/Desktop/notas.txt"), 1024),
            Ok(())
        );
    }

    #[test]
    fn file_over_limit_is_rejected() {
        assert_eq!(
            validate_file(
                Path::new("C:/Users/aaron/Desktop/notas.txt"),
                MAX_FILE_BYTES + 1
            ),
            Err(FileError::TooLarge)
        );
    }

    #[test]
    fn sensitive_names_are_rejected() {
        for name in [
            ".env",
            "id_rsa",
            "server.key",
            "cert.pem",
            "wallet.p12",
            "credentials.json",
        ] {
            assert_eq!(
                validate_file(&Path::new("C:/Users/aaron/Desktop").join(name), 10),
                Err(FileError::SensitiveName),
                "{}",
                name
            );
        }
    }
}
