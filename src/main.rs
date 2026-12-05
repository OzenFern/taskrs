mod app;
mod db;
mod error;
mod handlers;
mod models;
mod routes;
mod state;

use crate::app::create_router;
use crate::db::init_db;
use crate::state::AppState;
use std::sync::OnceLock;
use tokio::time::Instant;

static START_TIME: OnceLock<Instant> = OnceLock::new();

#[tokio::main]
async fn main() {
    START_TIME.set(Instant::now()).ok();
    dotenvy::dotenv().ok();

    let db = init_db().await.expect("Failed to initialize database");

    let app = create_router(AppState { db });

    let listen = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("taskrs running at http://localhost:3000");

    axum::serve(listen, app).await.unwrap();
}
