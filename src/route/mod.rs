use axum::{
    Router,
    http::{HeaderValue, Method, header},
};
use tower_http::cors::CorsLayer;

use crate::state::AppState;

pub fn create_app(state: AppState) -> Router {
    // 构造 CORS 策略：部署时用 CORS_ORIGIN 覆盖，例如 https://todo.example.com
    let origin_text =
        std::env::var("CORS_ORIGIN").unwrap_or_else(|_| "http://localhost:3000".to_string());
    let origin = origin_text
        .parse::<HeaderValue>()
        .unwrap_or_else(|_| HeaderValue::from_static("http://localhost:3000"));
    let cors = CorsLayer::new()
        .allow_origin(origin)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION])
        .allow_credentials(false);
    Router::new()
        .nest("/api/v1/users", crate::modules::user::route::user_routes())
        .nest("/api/v1/posts", crate::modules::post::route::post_routes())
        .nest("/api/v1/todos", crate::modules::todo::route::todo_routes())
        .nest(
            "/api/v1/todos/sync",
            crate::modules::todo_sync::route::todo_sync_routes(),
        )
        .layer(cors)
        .with_state(state)
}
