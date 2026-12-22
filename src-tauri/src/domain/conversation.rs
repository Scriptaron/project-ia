use crate::domain::settings::StoreError;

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
    pub fn push(&mut self, message: Message) {
        self.messages.push(message);
    }

    pub fn messages(&self) -> &[Message] {
        &self.messages
    }

    pub fn from_messages(messages: Vec<Message>) -> Self {
        Self { messages }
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
    fn clear_empties_conversation() {
        let mut conversation = Conversation::from_messages(vec![Message::user("oi")]);
        conversation.clear();
        assert!(conversation.messages().is_empty());
    }
}
