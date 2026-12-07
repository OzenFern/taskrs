use crate::middlewares::metadata::{api_metrics_logger, request_metadata};
use crate::routes::{auth, health, tasks};
use crate::state::{ApiMetrics, AppState};
use axum::{Router, middleware, routing::get};
use dotenvy::var;
use time::Duration;
use tower_http::trace::TraceLayer;
use tower_sessions::cookie::SameSite;
use tower_sessions::{Expiry, SessionManagerLayer};
use tracing_appender::rolling::Rotation;
use tracing_appender::{non_blocking, rolling};
use tracing_subscriber::{
    EnvFilter, fmt::format::FmtSpan, fmt::layer, layer::SubscriberExt, registry,
    util::SubscriberInitExt,
};

pub fn create_router(state: AppState) -> Router {
    let session_layer = SessionManagerLayer::new(state.session_store.clone())
        .with_name("taskrs_session")
        .with_http_only(true)
        .with_same_site(SameSite::Lax)
        .with_secure(var("SECURE").unwrap_or_default() == "true")
        .with_expiry(Expiry::OnInactivity(Duration::hours(12)));

    Router::new()
        .route("/", get(|| async { "Welcome to taskrs, written in Rust." }))
        .nest("/health", health::routes())
        .nest("/tasks", tasks::routes())
        .nest("/auth", auth::routes())
        .with_state(state.clone())
        .layer(session_layer)
        .layer(middleware::from_fn(request_metadata))
        .layer(middleware::from_fn_with_state(
            ApiMetrics::new(),
            api_metrics_logger,
        ))
        .layer(TraceLayer::new_for_http())
}

pub fn init_tracing() -> non_blocking::WorkerGuard {
    let file_appender = rolling::RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("app")
        .filename_suffix("jsonl")
        .max_log_files(7)
        .build("./logs")
        .expect("RollingFileAppender failed to build");

    let (file_writer, guard) = non_blocking(file_appender);

    let terminal_layer = layer()
        .with_line_number(false)
        .with_file(false)
        .with_target(false)
        .with_span_events(FmtSpan::NEW | FmtSpan::CLOSE);

    let file_layer = layer()
        .json()
        .with_writer(file_writer)
        .with_ansi(false)
        .with_span_events(FmtSpan::NEW | FmtSpan::CLOSE);

    registry()
        .with(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("debug,sqlx=info")),
        )
        .with(terminal_layer)
        .with(file_layer)
        .init();

    guard
}
