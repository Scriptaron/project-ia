use crate::domain::settings::{Settings, SettingsStore, StoreError};
use rusqlite::{Connection, OptionalExtension, params};
use std::path::PathBuf;

pub struct SqliteSettings {
    path: PathBuf,
}

impl SqliteSettings {
    pub fn new(path: PathBuf) -> Result<Self, StoreError> {
        let conn = Connection::open(&path).map_err(|e| StoreError::Io(e.to_string()))?;

        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS settings (\
             key TEXT PRIMARY KEY, \
             value TEXT NOT NULL\
             );",
        )
        .map_err(|e| StoreError::Io(e.to_string()))?;

        Ok(Self { path })
    }
}

impl SettingsStore for SqliteSettings {
    fn load(&self) -> Result<Settings, StoreError> {
        let conn = Connection::open(&self.path).map_err(|e| StoreError::Io(e.to_string()))?;

        let raw: Option<String> = conn
            .query_row(
                "SELECT value FROM settings WHERE key = ?1",
                ["app"],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| StoreError::Io(e.to_string()))?;

        match raw {
            None => Ok(Settings::default()),
            Some(text) => {
                serde_json::from_str(&text).map_err(|e| StoreError::Decode(e.to_string()))
            }
        }
    }

    fn save(&self, settings: &Settings) -> Result<(), StoreError> {
        let value =
            serde_json::to_string(settings).map_err(|e| StoreError::Decode(e.to_string()))?;

        let conn = Connection::open(&self.path).map_err(|e| StoreError::Io(e.to_string()))?;

        conn.execute(
            "INSERT INTO settings(key, value) VALUES (?1, ?2) \
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params!["app", value],
        )
        .map_err(|e| StoreError::Io(e.to_string()))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn save_then_load_round_trips() {
        let path = temp_db("roundtrip");
        let store = SqliteSettings::new(path).unwrap();
        let wanted = Settings {
            always_on_top: false,
            start_minimized: true,
            model: "qwen2.5:0.5b".into(),
        };
        store.save(&wanted).unwrap();
        assert_eq!(store.load().unwrap(), wanted);
    }

    #[test]
    fn legacy_row_without_model_loads_with_empty_model() {
        let path = temp_db("legacy");
        let store = SqliteSettings::new(path.clone()).unwrap();
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute(
            "INSERT INTO settings(key, value) VALUES ('app', '{\"always_on_top\":true,\"start_minimized\":false}')",
            [],
        )
        .unwrap();

        let settings = store.load().unwrap();
        assert_eq!(settings.model, "");
    }

    #[test]
    fn first_run_uses_defaults() {
        let path = temp_db("first-run");
        let store = SqliteSettings::new(path).unwrap();
        assert_eq!(store.load().unwrap(), Settings::default());
    }

    #[test]
    fn corrupt_row_returns_decode_error() {
        let path = temp_db("corrupt");
        let store = SqliteSettings::new(path.clone()).unwrap();
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute(
            "INSERT INTO settings(key, value) VALUES ('app', '{') ON CONFLICT(key) DO UPDATE SET value = '{'",
            [],
        ).unwrap();
        assert!(matches!(store.load().unwrap_err(), StoreError::Decode(_)));
    }
    fn temp_db(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("ia-{}-{}-{}.db", name, std::process::id(), nanos))
    }
}
