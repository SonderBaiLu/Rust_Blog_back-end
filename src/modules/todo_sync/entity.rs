use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct TodoSyncState {
    pub user_id: Uuid,
    pub state: Value,
    pub version: i64,
    pub updated_at: DateTime<Utc>,
}
