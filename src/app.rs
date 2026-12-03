use crate::state::AppState;
use axum::{Router, routing::get};
use axum::http::StatusCode;

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(|| async { "Welcome to taskrs, written in Rust." }))
        .route("/health", get(|| async { (StatusCode::OK, "healthy") }))
        .nest("/tasks", crate::routes::tasks::routes())
        .with_state(state)
}
