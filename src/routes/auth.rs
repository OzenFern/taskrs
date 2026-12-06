use axum::{Router, routing::post};

use crate::{handlers::auth::register, state::AppState};

pub fn routes() -> Router<AppState> {
    Router::new().route("/register", post(register))
}
