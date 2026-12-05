use crate::routes;
use crate::state::AppState;
use axum::{Router, routing::get};

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(|| async { "Welcome to taskrs, written in Rust." }))
        .nest("/health", routes::health::routes())
        .nest("/tasks", routes::tasks::routes())
        .with_state(state)
}
