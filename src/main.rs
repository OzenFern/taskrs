mod models;
mod state;

use crate::models::task::Task;
use axum::{Router, routing::get};

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(root));

    let listen = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("taskrs running at http://localhost:3000");

    axum::serve(listen, app).await.unwrap();
}
fn seed_tasks() -> Vec<Task> {
    vec![
        Task {
            id: 1,
            name: "".to_string(),
            done: false,
        },
        Task {
            id: 2,
            name: "".to_string(),
            done: false,
        },
        Task {
            id: 3,
            name: "".to_string(),
            done: false,
        },
    ]
}

async fn root() -> &'static str {
    "Hello, from Axum!"
}
