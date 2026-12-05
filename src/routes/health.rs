use crate::handlers::health::{health_response, live_response, ready_response};
use crate::state::AppState;
use axum::{Router, routing::get};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(health_response))
        .route("/live", get(live_response))
        .route("/ready", get(ready_response))
}
