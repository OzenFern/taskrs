use crate::START_TIME;
use crate::models::health::{CheckStatus, DatabaseCheck, HealthResponse, Status};
use crate::state::AppState;
use axum::{Json, extract::State, http::StatusCode};
use std::time::{Duration, Instant};
use tokio::time::timeout;
use tracing::{error, instrument};

#[instrument]
pub async fn health_response() -> (StatusCode, Json<String>) {
    (StatusCode::OK, Json("healthy".to_string()))
}

#[instrument]
pub async fn live_response() -> Json<HealthResponse> {
    let uptime = START_TIME.get().map(|t| t.elapsed().as_secs()).unwrap_or(0);

    Json(HealthResponse::live(uptime))
}

#[instrument(skip_all)]
pub async fn ready_response(State(state): State<AppState>) -> (StatusCode, Json<HealthResponse>) {
    let start_time = Instant::now();

    let result = timeout(
        Duration::from_secs(2),
        sqlx::query("SELECT 1").execute(&state.db),
    )
    .await;

    let latency_ms = start_time.elapsed().as_millis();

    let (code, status, check) = match result {
        Ok(Ok(_)) => (StatusCode::OK, Status::Ready, CheckStatus::Up),
        Ok(Err(e)) => {
            error!("readiness check failed: {e}");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Status::NotReady,
                CheckStatus::Down,
            )
        }
        Err(e) => {
            error!("readiness check timeout: {e}");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Status::NotReady,
                CheckStatus::Down,
            )
        }
    };

    let body = HealthResponse::ready(
        status,
        DatabaseCheck {
            status: check,
            latency_ms,
        },
    );

    (code, Json(body))
}
