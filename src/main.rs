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
use tracing::{debug, info};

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

    let _deletion_task = spawn(
        session_store
            .clone()
            .continuously_delete_expired(tokio::time::Duration::from_mins(1)),
    );

    debug!("Deletion task scheduled");

    let app = create_router(AppState { db, session_store });

    debug!("Router created");

    let listen = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    info!("taskrs running at http://localhost:3000");

    axum::serve(listen, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
}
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
