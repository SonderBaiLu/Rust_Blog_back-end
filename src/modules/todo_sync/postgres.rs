use async_trait::async_trait;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use super::{entity::TodoSyncState, repository::TodoSyncRepository};

#[derive(Clone)]
pub struct PgTodoSyncRepository {
    pool: PgPool,
}

impl PgTodoSyncRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TodoSyncRepository for PgTodoSyncRepository {
    async fn get_state(&self, user_id: Uuid) -> Result<Option<TodoSyncState>, sqlx::Error> {
        sqlx::query_as::<_, TodoSyncState>(
            r#"
            select user_id, state, version, updated_at
            from todo_sync_state
            where user_id = $1
            "#,
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
    }

    async fn save_state(&self, user_id: Uuid, state: &Value) -> Result<TodoSyncState, sqlx::Error> {
        sqlx::query_as::<_, TodoSyncState>(
            r#"
            insert into todo_sync_state (user_id, state, version, updated_at)
            values ($1, $2, 1, now())
            on conflict (user_id) do update
            set state = excluded.state,
                version = todo_sync_state.version + 1,
                updated_at = now()
            returning user_id, state, version, updated_at
            "#,
        )
        .bind(user_id)
        .bind(state)
        .fetch_one(&self.pool)
        .await
    }

    async fn list_attachment_ids(&self, user_id: Uuid) -> Result<Vec<Uuid>, sqlx::Error> {
        let rows: Vec<(Uuid,)> = sqlx::query_as(
            "select id from todo_attachment_blobs where user_id = $1",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|(id,)| id).collect())
    }

    async fn put_attachment(
        &self,
        user_id: Uuid,
        id: Uuid,
        file_name: &str,
        mime_type: &str,
        size_bytes: i32,
        data: &[u8],
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            insert into todo_attachment_blobs
                (id, user_id, file_name, mime_type, size_bytes, data)
            values ($1, $2, $3, $4, $5, $6)
            on conflict (id) do update
            set file_name = excluded.file_name,
                mime_type = excluded.mime_type,
                size_bytes = excluded.size_bytes,
                data = excluded.data
            where todo_attachment_blobs.user_id = excluded.user_id
            "#,
        )
        .bind(id)
        .bind(user_id)
        .bind(file_name)
        .bind(mime_type)
        .bind(size_bytes)
        .bind(data)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_attachment(
        &self,
        user_id: Uuid,
        id: Uuid,
    ) -> Result<Option<(String, String, Vec<u8>)>, sqlx::Error> {
        sqlx::query_as(
            r#"
            select file_name, mime_type, data
            from todo_attachment_blobs
            where user_id = $1 and id = $2
            "#,
        )
        .bind(user_id)
        .bind(id)
        .fetch_optional(&self.pool)
        .await
    }
}
