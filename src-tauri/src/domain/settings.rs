pub const DEFAULT_MODEL: &str = "qwen2.5:0.5b";

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Settings {
    pub always_on_top: bool,
    pub start_minimized: bool,
    #[serde(default)]
    pub model: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            always_on_top: true,
            start_minimized: false,
            model: DEFAULT_MODEL.into(),
        }
    }
}

pub fn resolve_model(settings: &Settings, env_model: Option<&str>) -> String {
    let saved = settings.model.trim();
    if !saved.is_empty() {
        return saved.to_string();
    }
    env_model
        .map(str::trim)
        .filter(|model| !model.is_empty())
        .unwrap_or(DEFAULT_MODEL)
        .to_string()
}

#[derive(Debug)]
pub enum StoreError {
    Io(String),
    Decode(String),
}

pub trait SettingsStore: Send + Sync {
    fn load(&self) -> Result<Settings, StoreError>;
    fn save(&self, settings: &Settings) -> Result<(), StoreError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_keep_companion_visible() {
        let s = Settings::default();
        assert!(s.always_on_top);
        assert!(!s.start_minimized);
    }

    #[test]
    fn default_model_is_the_installed_one() {
        assert_eq!(Settings::default().model, "qwen2.5:0.5b");
    }

    #[test]
    fn saved_model_wins_over_environment() {
        let settings = Settings {
            model: "qwen2.5:0.5b".into(),
            ..Settings::default()
        };
        assert_eq!(resolve_model(&settings, Some("llama3.2")), "qwen2.5:0.5b");
    }

    #[test]
    fn environment_used_when_saved_model_is_empty() {
        let settings = Settings {
            model: String::new(),
            ..Settings::default()
        };
        assert_eq!(resolve_model(&settings, Some("llama3.2")), "llama3.2");
    }

    #[test]
    fn default_model_used_when_nothing_is_configured() {
        let settings = Settings {
            model: String::new(),
            ..Settings::default()
        };
        assert_eq!(resolve_model(&settings, None), "qwen2.5:0.5b");
    }
}
