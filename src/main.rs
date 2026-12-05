mod app;
mod db;
mod error;
mod handlers;
mod models;
mod routes;
mod state;

use crate::app::{create_router, init_tracing};
use crate::db::init_db;
use crate::state::AppState;
use std::sync::OnceLock;
use tokio::{select, signal, time::Instant};
use tracing::info;

static START_TIME: OnceLock<Instant> = OnceLock::new();

#[tokio::main]
async fn main() {
    START_TIME.set(Instant::now()).ok();
    dotenvy::dotenv().ok();

    let _guard = init_tracing();

    let db = init_db().await.expect("Failed to initialize database");
    info!("Initializing database");

    let app = create_router(AppState { db });

    let listen = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    info!("taskrs running at http://localhost:3000");

    axum::serve(listen, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
}
// TODO: Implement graceful shutdown
async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = tokio::signal::unix::signal(
        SignalKind::terminate().expect("termination signal not supported"),
    )
    .recv()
    .await;

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    select! {
        _ = ctrl_c => info!("received Ctrl+C signal"),
        _ = terminate => info!("SIGTERM received"),
    }

    info!("Starting graceful shutdown");
}
