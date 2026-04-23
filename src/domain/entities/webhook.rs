use chrono::{DateTime, Utc};
use uuid::Uuid;

pub struct WebhookEntity {
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    pub discussion_id: u64,
    pub secret_key: Uuid,
    pub olvid_identity_key: Uuid,
    pub created_at: DateTime<Utc>,
}

pub struct OlvidBotName(String);
pub struct OlvidDiscussionName(String);