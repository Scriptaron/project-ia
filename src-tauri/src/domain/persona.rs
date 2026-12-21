use crate::domain::settings::StoreError;
use serde::{Deserialize, Serialize};

fn default_id() -> String {
    "ia".into()
}

fn default_name() -> String {
    "I.A".into()
}

fn default_greeting() -> String {
    "Estou aqui. Pode falar.".into()
}

fn default_tone() -> String {
    "calmo e direto".into()
}

fn default_instructions() -> String {
    "Você é o I.A, um companheiro local e privado. Responda em português, com clareza, sem inventar habilidades.".into()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Persona {
    #[serde(default = "default_id")]
    pub id: String,
    #[serde(default = "default_name")]
    pub name: String,
    #[serde(default = "default_greeting")]
    pub greeting: String,
    #[serde(default = "default_tone")]
    pub tone: String,
    #[serde(default = "default_instructions")]
    pub instructions: String,
}

impl Default for Persona {
    fn default() -> Self {
        Self {
            id: default_id(),
            name: default_name(),
            greeting: default_greeting(),
            tone: default_tone(),
            instructions: default_instructions(),
        }
    }
}

pub trait PersonaStore: Send + Sync {
    fn load(&self) -> Result<Persona, StoreError>;
    fn save(&self, persona: &Persona) -> Result<(), StoreError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_persona_is_original() {
        let persona = Persona::default();
        assert_eq!(persona.name, "I.A");
        assert!(!persona.greeting.is_empty());
        assert!(!persona.instructions.is_empty());
        assert!(!persona.id.is_empty());
    }
}
