use axum::{
    body::Body,
    extract::{Multipart, Path, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use uuid::Uuid;

use crate::{
    error::AppError,
    extractors::AuthUser,
    modules::todo_sync::dto::{SyncPushRequest, SyncResponse},
    state::AppState,
};

/// GET /api/v1/todos/sync
pub async fn pull(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> Result<Json<SyncResponse>, AppError> {
    let resp = state.todo_sync_service.pull(auth_user.id).await?;
    Ok(Json(resp))
}

/// PUT /api/v1/todos/sync
pub async fn push(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Json(req): Json<SyncPushRequest>,
) -> Result<Json<SyncResponse>, AppError> {
    let resp = state.todo_sync_service.push(auth_user.id, req).await?;
    Ok(Json(resp))
}

/// POST /api/v1/todos/sync/attachments/{id}
/// multipart 字段：file_name / mime / file
pub async fn upload_attachment(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
    mut multipart: Multipart,
) -> Result<StatusCode, AppError> {
    let mut file_name = String::from("attachment");
    let mut mime = String::from("application/octet-stream");
    let mut data: Option<Vec<u8>> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("附件解析失败：{e}")))?
    {
        let name = field.name().unwrap_or_default().to_string();
        match name.as_str() {
            "file_name" => {
                file_name = field
                    .text()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("文件名读取失败：{e}")))?;
            }
            "mime" => {
                mime = field
                    .text()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("MIME 读取失败：{e}")))?;
            }
            "file" => {
                data = Some(
                    field
                        .bytes()
                        .await
                        .map_err(|e| AppError::BadRequest(format!("附件读取失败：{e}")))?
                        .to_vec(),
                );
            }
            _ => {}
        }
    }

    let data = data.ok_or_else(|| AppError::BadRequest("缺少 file 字段".to_string()))?;
    state
        .todo_sync_service
        .upload_attachment(auth_user.id, id, &file_name, &mime, &data)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

/// GET /api/v1/todos/sync/attachments/{id}
pub async fn download_attachment(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Response, AppError> {
    let (_file_name, mime, data) = state
        .todo_sync_service
        .download_attachment(auth_user.id, id)
        .await?;

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::CACHE_CONTROL, "private, max-age=3600")
        .body(Body::from(data))
        .map_err(|e| AppError::Internal(format!("构建附件响应失败：{e}")))
        .map(|resp| resp.into_response())
}
