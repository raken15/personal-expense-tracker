use axum::{Json, Router, routing::get};
use std::net::SocketAddr;

async fn health_live() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/health/live", get(health_live));
    let address = SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("bind API listener");

    println!("API listening on http://{address}");
    axum::serve(listener, app).await.expect("serve API");
}
