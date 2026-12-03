mod models;

use axum::{Router, routing::get};

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(root));

    let listen = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("taskrs running at http://localhost:3000");

    axum::serve(listen, app).await.unwrap();
}

async fn root() -> &'static str {
    "Hello, from Axum!"
}
