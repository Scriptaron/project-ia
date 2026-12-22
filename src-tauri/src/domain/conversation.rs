use crate::domain::settings::StoreError;

pub const MAX_MESSAGES: usize = 50;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Role {
    System,
    User,
    Assistant,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub role: Role,
    pub content: String,
}

impl Message {
    pub fn system(text: impl Into<String>) -> Self {
        Self {
            role: Role::System,
            content: text.into(),
        }
    }

    pub fn user(text: impl Into<String>) -> Self {
        Self {
            role: Role::User,
            content: text.into(),
        }
    }

    pub fn assistant(text: impl Into<String>) -> Self {
        Self {
            role: Role::Assistant,
            content: text.into(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Conversation {
    messages: Vec<Message>,
}

impl Conversation {
    fn trim(&mut self) {
        if self.messages.len() > MAX_MESSAGES {
            let excess = self.messages.len() - MAX_MESSAGES;
            self.messages.drain(..excess);
        }
    }

    pub fn push(&mut self, message: Message) {
        self.messages.push(message);
        self.trim();
    }

    pub fn messages(&self) -> &[Message] {
        &self.messages
    }

    pub fn from_messages(messages: Vec<Message>) -> Self {
        let mut conversation = Self { messages };
        conversation.trim();
        conversation
    }

    pub fn clear(&mut self) {
        self.messages.clear();
    }
}

pub trait ConversationStore: Send + Sync {
    fn load(&self) -> Result<Conversation, StoreError>;
    fn append(&self, message: &Message) -> Result<(), StoreError>;
    fn clear(&self) -> Result<(), StoreError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_messages_restores_order() {
        let conversation =
            Conversation::from_messages(vec![Message::user("oi"), Message::assistant("olá")]);
        assert_eq!(conversation.messages()[0].content, "oi");
        assert_eq!(conversation.messages()[1].content, "olá");
    }

    #[test]
    fn push_trims_to_last_fifty() {
        let mut conversation = Conversation::default();
        for index in 0..60 {
            conversation.push(Message::user(format!("m{}", index)));
        }
        let messages = conversation.messages();
        assert_eq!(messages.len(), 50);
        assert_eq!(messages[0].content, "m10");
    }

    #[test]
    fn from_messages_trims_to_last_fifty() {
        let messages = (0..60)
            .map(|index| Message::user(format!("m{}", index)))
            .collect();
        let conversation = Conversation::from_messages(messages);
        assert_eq!(conversation.messages().len(), 50);
        assert_eq!(conversation.messages()[0].content, "m10");
    }

    #[test]
    fn clear_empties_conversation() {
        let mut conversation = Conversation::from_messages(vec![Message::user("oi")]);
        conversation.clear();
        assert!(conversation.messages().is_empty());
    }
}
