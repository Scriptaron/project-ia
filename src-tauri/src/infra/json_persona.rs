use crate::domain::persona::{Persona, PersonaStore};
use crate::domain::settings::StoreError;
use std::io::ErrorKind;
use std::path::PathBuf;

pub struct JsonPersonaStore {
    path: PathBuf,
}

impl JsonPersonaStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl PersonaStore for JsonPersonaStore {
    fn load(&self) -> Result<Persona, StoreError> {
        match std::fs::read_to_string(&self.path) {
            Ok(text) => {
                let mut persona: Persona =
                    serde_json::from_str(&text).map_err(|e| StoreError::Decode(e.to_string()))?;
                if persona.name.trim().is_empty() {
                    persona.name = Persona::default().name;
                }
                Ok(persona)
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {
                let persona = Persona::default();
                self.save(&persona)?;
                Ok(persona)
            }
            Err(error) => Err(StoreError::Io(error.to_string())),
        }
    }

    fn save(&self, persona: &Persona) -> Result<(), StoreError> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| StoreError::Io(e.to_string()))?;
        }
        let text =
            serde_json::to_string_pretty(persona).map_err(|e| StoreError::Decode(e.to_string()))?;
        let temp = self.path.with_extension("json.tmp");
        if let Err(error) = std::fs::write(&temp, text) {
            let _ = std::fs::remove_file(&temp);
            return Err(StoreError::Io(error.to_string()));
        }
        if let Err(error) = std::fs::rename(&temp, &self.path) {
            let _ = std::fs::remove_file(&temp);
            return Err(StoreError::Io(error.to_string()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_path(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "ia-persona-{}-{}-{}.json",
            name,
            std::process::id(),
            nanos
        ))
    }

    #[test]
    fn missing_manifest_uses_default() {
        let path = temp_path("missing");
        let store = JsonPersonaStore::new(path.clone());

        let loaded = store.load().unwrap();

        assert_eq!(loaded, Persona::default());
        assert!(path.exists());
    }

    #[test]
    fn invalid_manifest_returns_decode_error() {
        let path = temp_path("invalid");
        std::fs::write(&path, "{").unwrap();
        let store = JsonPersonaStore::new(path);

        assert!(matches!(store.load().unwrap_err(), StoreError::Decode(_)));
    }

    #[test]
    fn partial_manifest_uses_field_defaults() {
        let path = temp_path("partial");
        std::fs::write(&path, r#"{"name":"Voz Local"}"#).unwrap();
        let store = JsonPersonaStore::new(path);
        let defaults = Persona::default();

        let loaded = store.load().unwrap();

        assert_eq!(loaded.name, "Voz Local");
        assert_eq!(loaded.greeting, defaults.greeting);
        assert_eq!(loaded.instructions, defaults.instructions);
        assert_eq!(loaded.id, defaults.id);
    }

    #[test]
    fn blank_name_uses_default_name() {
        let path = temp_path("blank-name");
        std::fs::write(&path, r#"{"name":"   "}"#).unwrap();
        let store = JsonPersonaStore::new(path);

        assert_eq!(store.load().unwrap().name, Persona::default().name);
    }

    #[test]
    fn save_leaves_no_temp_file() {
        let path = temp_path("atomic");
        let store = JsonPersonaStore::new(path.clone());

        store.save(&Persona::default()).unwrap();

        assert!(path.exists());
        assert!(!path.with_extension("json.tmp").exists());
    }

    #[test]
    fn roundtrip_preserves_utf8_accents() {
        let path = temp_path("utf8");
        let store = JsonPersonaStore::new(path);
        let wanted = Persona {
            instructions: "Você é o I.A. Responda em português.".into(),
            ..Persona::default()
        };

        store.save(&wanted).unwrap();

        let loaded = store.load().unwrap();
        assert_eq!(loaded.instructions, wanted.instructions);
        assert!(!loaded.instructions.contains(char::REPLACEMENT_CHARACTER));
    }

    #[test]
    fn save_overwrites_existing_manifest() {
        let path = temp_path("overwrite");
        let store = JsonPersonaStore::new(path.clone());
        let first = Persona {
            name: "Primeiro".into(),
            ..Persona::default()
        };
        let second = Persona {
            name: "Segundo".into(),
            ..Persona::default()
        };

        store.save(&first).unwrap();
        store.save(&second).unwrap();

        assert_eq!(store.load().unwrap().name, "Segundo");
        assert!(!path.with_extension("json.tmp").exists());
    }

    #[test]
    fn failed_rename_leaves_no_temp_and_keeps_original() {
        let path = temp_path("failed-rename");
        let store = JsonPersonaStore::new(path.clone());
        let temp = path.with_extension("json.tmp");
        let original = Persona {
            name: "Original".into(),
            ..Persona::default()
        };
        store.save(&original).unwrap();

        // Substitui o destino por diretório: rename falha no Windows.
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();

        let updated = Persona {
            name: "Novo".into(),
            ..Persona::default()
        };
        assert!(store.save(&updated).is_err());
        assert!(!temp.exists());
        assert!(path.is_dir());
    }

    #[test]
    fn roundtrip_saves_manifest() {
        let path = temp_path("roundtrip");
        let store = JsonPersonaStore::new(path);
        let wanted = Persona {
            id: "privado".into(),
            name: "Voz Local".into(),
            greeting: "Oi.".into(),
            tone: "seco".into(),
            instructions: "Responda curto.".into(),
        };

        store.save(&wanted).unwrap();

        assert_eq!(store.load().unwrap(), wanted);
    }
}
