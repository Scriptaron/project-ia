use crate::domain::file_access::validate_file;
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
pub struct PickedFile {
    pub path: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReadFile {
    pub name: String,
    pub content: String,
}

fn describe(error: crate::domain::file_access::FileError) -> String {
    match error {
        crate::domain::file_access::FileError::TooLarge => "Arquivo acima de 256 KiB.".into(),
        crate::domain::file_access::FileError::SensitiveName => {
            "Arquivo sensível bloqueado.".into()
        }
        crate::domain::file_access::FileError::InvalidPath => "Caminho inválido.".into(),
    }
}

pub fn file_read_impl(path: &str, log_dir: Option<&Path>) -> Result<ReadFile, String> {
    let file = Path::new(path);
    let metadata = std::fs::metadata(file).map_err(|e| format!("Não consegui abrir: {}", e))?;
    validate_file(file, metadata.len()).map_err(describe)?;
    let content = std::fs::read_to_string(file).map_err(|e| format!("Não consegui ler: {}", e))?;
    let name = file
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("arquivo")
        .to_string();
    if let Some(dir) = log_dir {
        crate::infra::log::log(dir, "file_read", path);
    }
    Ok(ReadFile { name, content })
}

#[tauri::command]
pub fn file_pick() -> Result<Option<PickedFile>, String> {
    let picked = rfd::FileDialog::new().pick_file();
    Ok(picked.map(|path| PickedFile {
        path: path.to_string_lossy().to_string(),
        name: path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| "arquivo".into()),
    }))
}

#[tauri::command]
pub fn file_read(path: String, app: tauri::AppHandle) -> Result<ReadFile, String> {
    use tauri::Manager;
    let log_dir = app.path().app_data_dir().ok().map(|dir| dir.join("logs"));
    file_read_impl(&path, log_dir.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_path(name: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "ia-read-{}-{}-{}.txt",
            name,
            std::process::id(),
            nanos
        ))
    }

    #[test]
    fn reads_allowed_file() {
        let path = temp_path("ok");
        std::fs::write(&path, "conteúdo de teste").unwrap();

        let read = file_read_impl(&path.to_string_lossy(), None).unwrap();

        assert_eq!(read.content, "conteúdo de teste");
        assert!(read.name.ends_with(".txt"));
    }

    #[test]
    fn rejects_sensitive_file() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("ia-env-{}-{}", std::process::id(), nanos));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join(".env");
        std::fs::write(&path, "SEGREDO=1").unwrap();

        let error = file_read_impl(&path.to_string_lossy(), None).unwrap_err();

        assert!(error.contains("sensível"));
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_dir(&dir);
    }
}
