use crate::domain::conversation::{Conversation, ConversationStore, Message, Role};
use crate::domain::settings::StoreError;
use rusqlite::{Connection, params};
use std::path::PathBuf;

const MAX_MESSAGES: usize = 50;

pub struct SqliteConversation {
    path: PathBuf,
}

impl SqliteConversation {
    pub fn new(path: PathBuf) -> Result<Self, StoreError> {
        let conn = Connection::open(&path).map_err(|e| StoreError::Io(e.to_string()))?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS messages (\
             id INTEGER PRIMARY KEY AUTOINCREMENT, \
             role TEXT NOT NULL, \
             content TEXT NOT NULL\
             );",
        )
        .map_err(|e| StoreError::Io(e.to_string()))?;
        Ok(Self { path })
    }
}

fn role_name(role: &Role) -> &'static str {
    match role {
        Role::System => "system",
        Role::User => "user",
        Role::Assistant => "assistant",
    }
}

fn parse_role(value: &str) -> Role {
    match value {
        "assistant" => Role::Assistant,
        "system" => Role::System,
        _ => Role::User,
    }
}

impl ConversationStore for SqliteConversation {
    fn load(&self) -> Result<Conversation, StoreError> {
        let conn = Connection::open(&self.path).map_err(|e| StoreError::Io(e.to_string()))?;
        let mut statement = conn
            .prepare("SELECT role, content FROM messages ORDER BY id ASC")
            .map_err(|e| StoreError::Io(e.to_string()))?;
        let rows = statement
            .query_map([], |row| {
                let role: String = row.get(0)?;
                let content: String = row.get(1)?;
                Ok(Message {
                    role: parse_role(&role),
                    content,
                })
            })
            .map_err(|e| StoreError::Io(e.to_string()))?;

        let mut messages = Vec::new();
        for row in rows {
            messages.push(row.map_err(|e| StoreError::Io(e.to_string()))?);
        }
        Ok(Conversation::from_messages(messages))
    }

    fn append(&self, message: &Message) -> Result<(), StoreError> {
        let conn = Connection::open(&self.path).map_err(|e| StoreError::Io(e.to_string()))?;
        conn.execute(
            "INSERT INTO messages(role, content) VALUES (?1, ?2)",
            params![role_name(&message.role), message.content],
        )
        .map_err(|e| StoreError::Io(e.to_string()))?;
        conn.execute(
            "DELETE FROM messages WHERE id NOT IN \
             (SELECT id FROM messages ORDER BY id DESC LIMIT ?1)",
            params![MAX_MESSAGES as i64],
        )
        .map_err(|e| StoreError::Io(e.to_string()))?;
        Ok(())
    }

    fn clear(&self) -> Result<(), StoreError> {
        let conn = Connection::open(&self.path).map_err(|e| StoreError::Io(e.to_string()))?;
        conn.execute("DELETE FROM messages", [])
            .map_err(|e| StoreError::Io(e.to_string()))?;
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
            "ia-conv-{}-{}-{}.db",
            name,
            std::process::id(),
            nanos
        ))
    }

    #[test]
    fn first_run_returns_empty_conversation() {
        let store = SqliteConversation::new(temp_path("first")).unwrap();
        assert!(store.load().unwrap().messages().is_empty());
    }

    #[test]
    fn append_then_load_restores_messages() {
        let store = SqliteConversation::new(temp_path("roundtrip")).unwrap();
        store.append(&Message::user("oi")).unwrap();
        store.append(&Message::assistant("olá")).unwrap();

        let messages = store.load().unwrap().messages().to_vec();
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].content, "oi");
        assert_eq!(messages[1].content, "olá");
    }

    #[test]
    fn clear_removes_all_messages() {
        let store = SqliteConversation::new(temp_path("clear")).unwrap();
        store.append(&Message::user("oi")).unwrap();
        store.clear().unwrap();
        assert!(store.load().unwrap().messages().is_empty());
    }

    #[test]
    fn keeps_only_the_last_fifty_messages() {
        let store = SqliteConversation::new(temp_path("limit")).unwrap();
        for index in 0..60 {
            store.append(&Message::user(format!("m{}", index))).unwrap();
        }

        let messages = store.load().unwrap().messages().to_vec();
        assert_eq!(messages.len(), 50);
        assert_eq!(messages[0].content, "m10");
        assert_eq!(messages[49].content, "m59");
    }
}
