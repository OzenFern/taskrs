mod app;
pub mod auth;
mod db;
mod error;
mod handlers;
mod middlewares;
mod models;
mod routes;
mod state;

use crate::app::{create_router, init_tracing};
use crate::db::init_db;
use crate::state::AppState;
use std::sync::OnceLock;
use tokio::{select, signal, spawn, time::Instant};
use tower_sessions::ExpiredDeletion;
use tower_sessions_sqlx_store::PostgresStore;
use tracing::{debug, error, info};

#[cfg(unix)]
use tokio::signal::unix::SignalKind;

static START_TIME: OnceLock<Instant> = OnceLock::new();

#[tokio::main]
async fn main() {
    START_TIME.set(Instant::now()).ok();
    dotenvy::dotenv().ok();

    let _guard = init_tracing();

    let db = init_db().await.expect("Failed to initialize database");
    info!("Initializing database");

    let session_store = PostgresStore::new(db.clone());
    debug!("Session store created");

    session_store
        .migrate()
        .await
        .expect("Session Store: Failed to migrate database");

    debug!("Session store migrated");

    let deletion_task = spawn(
        session_store
            .clone()
            .continuously_delete_expired(tokio::time::Duration::from_mins(1)),
    );

    debug!("Deletion task scheduled");

    let app = create_router(AppState { db, session_store });

    debug!("Router created");

    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let listen = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .unwrap();
    info!("taskrs running at http://localhost:{port}");

    if let Err(e) = axum::serve(listen, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
    {
        error!("server error: {e}");
    }

    deletion_task.abort();
    info!("shutdown complete");
}
async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    select! {
        _ = ctrl_c => info!("received Ctrl+C signal"),
        _ = terminate => info!("SIGTERM received"),
    }

    info!("Starting graceful shutdown");
}
