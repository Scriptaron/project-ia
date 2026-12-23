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

pub fn system_prompt(persona: &Persona) -> Option<String> {
    let instructions = persona.instructions.trim();
    let tone = persona.tone.trim();
    let mut parts = Vec::new();
    if !instructions.is_empty() {
        parts.push(instructions.to_string());
    }
    if !tone.is_empty() {
        parts.push(format!("Tom: {}", tone));
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("\n"))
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
    fn system_prompt_combines_instructions_and_tone() {
        let persona = Persona::default();
        let prompt = system_prompt(&persona).unwrap();
        assert!(prompt.contains(&persona.instructions));
        assert!(prompt.contains(&format!("Tom: {}", persona.tone)));
    }

    #[test]
    fn system_prompt_omits_tone_line_when_blank() {
        let persona = Persona {
            tone: "   ".into(),
            ..Persona::default()
        };
        let prompt = system_prompt(&persona).unwrap();
        assert!(!prompt.contains("Tom:"));
        assert!(prompt.contains(&persona.instructions));
    }

    #[test]
    fn system_prompt_uses_tone_when_instructions_blank() {
        let persona = Persona {
            instructions: String::new(),
            tone: "seco".into(),
            ..Persona::default()
        };
        assert_eq!(system_prompt(&persona).as_deref(), Some("Tom: seco"));
    }

    #[test]
    fn system_prompt_is_none_when_both_blank() {
        let persona = Persona {
            instructions: "  ".into(),
            tone: String::new(),
            ..Persona::default()
        };
        assert_eq!(system_prompt(&persona), None);
    }

    #[test]
    fn default_persona_is_original() {
        let persona = Persona::default();
        assert_eq!(persona.name, "I.A");
        assert!(!persona.greeting.is_empty());
        assert!(!persona.instructions.is_empty());
        assert!(!persona.id.is_empty());
    }
}
