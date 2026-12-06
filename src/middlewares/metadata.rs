use crate::state::ApiMetrics;
use axum::extract::State;
use axum::{extract::Request, middleware::Next, response::Response};
use std::sync::atomic::Ordering;
use tracing::{info, instrument};

#[instrument(skip_all)]
pub async fn request_metadata(req: Request, next: Next) -> Response {
    let start_time = std::time::Instant::now();

    info!("Incoming request, time: {:?}", start_time);
    info!(
        "User Agent: {}",
        req.headers().get("user-agent").unwrap().to_str().unwrap()
    );

    let response = next.run(req).await;

    let elapsed = start_time.elapsed().as_millis();

    info!("Request Completed");
    info!("Elapsed time: {}", elapsed);

    response
}

#[instrument(skip_all)]
pub async fn api_metrics_logger(
    State(state): State<ApiMetrics>,
    req: Request,
    next: Next,
) -> Response {
    info!("API Metrics (Initial): {:?}", state);

    info!(
        "Request Number: {}",
        state.total_requests.fetch_add(1, Ordering::Relaxed) + 1
    );
    let res = next.run(req).await;
    info!("Response Status {}", res.status());

    if res.status().is_success() {
        info!("Request completed");
        state.successful_responses.fetch_add(1, Ordering::Relaxed);
    } else {
        info!("Request failed");
        state.failed_responses.fetch_add(1, Ordering::Relaxed);
    }

    info!("API Metrics (Final): {:?}", state);
    res
}
