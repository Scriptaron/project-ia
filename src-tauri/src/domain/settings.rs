#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Settings {
    pub always_on_top: bool,
    pub start_minimized: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            always_on_top: true,
            start_minimized: false,
        }
    }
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
}
