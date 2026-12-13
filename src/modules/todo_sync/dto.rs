use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct SyncPushRequest {
    /// { tasks: [...], lists: [...], tags: [...] }
    pub state: Value,
    #[serde(default)]
    pub base_version: i64,
}

#[derive(Debug, Serialize)]
pub struct SyncResponse {
    pub state: Value,
    pub version: i64,
    pub updated_at: Option<DateTime<Utc>>,
    /// 服务端已存在的附件 blob id，客户端据此决定上传/下载
    pub attachment_ids: Vec<Uuid>,
}
