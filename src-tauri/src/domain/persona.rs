use crate::domain::settings::StoreError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Persona {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub greeting: String,
    #[serde(default)]
    pub tone: String,
    #[serde(default)]
    pub instructions: String,
}

impl Default for Persona {
    fn default() -> Self {
        Self {
            id: "ia".into(),
            name: "I.A".into(),
            greeting: "Estou aqui. Pode falar.".into(),
            tone: "calmo e direto".into(),
            instructions: "Você é o I.A, um companheiro local e privado. Responda em português, com clareza, sem inventar habilidades.".into(),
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
