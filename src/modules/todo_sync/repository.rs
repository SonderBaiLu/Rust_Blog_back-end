use async_trait::async_trait;
use serde_json::Value;
use uuid::Uuid;

use super::entity::TodoSyncState;

#[async_trait]
pub trait TodoSyncRepository: Send + Sync {
    async fn get_state(&self, user_id: Uuid) -> Result<Option<TodoSyncState>, sqlx::Error>;
    async fn save_state(&self, user_id: Uuid, state: &Value) -> Result<TodoSyncState, sqlx::Error>;
    async fn list_attachment_ids(&self, user_id: Uuid) -> Result<Vec<Uuid>, sqlx::Error>;
    async fn put_attachment(
        &self,
        user_id: Uuid,
        id: Uuid,
        file_name: &str,
        mime_type: &str,
        size_bytes: i32,
        data: &[u8],
    ) -> Result<(), sqlx::Error>;
    async fn get_attachment(
        &self,
        user_id: Uuid,
        id: Uuid,
    ) -> Result<Option<(String, String, Vec<u8>)>, sqlx::Error>;
}
