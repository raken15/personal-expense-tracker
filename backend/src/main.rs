use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use personal_expense_tracker_api::{
    auth::{self, Authenticator},
    config::{Config, DB_ACQUIRE_TIMEOUT, DB_IDLE_TIMEOUT, DB_POOL_MAX_CONNECTIONS},
};
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::time::Duration;
use tracing_subscriber::EnvFilter;

async fn health_live() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
}

async fn health_ready(
    State((pool, _)): State<(PgPool, Option<Authenticator>)>,
) -> (StatusCode, Json<serde_json::Value>) {
    match sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&pool)
        .await
    {
        Ok(_) => (
            StatusCode::OK,
            Json(serde_json::json!({ "status": "ready" })),
        ),
        Err(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({ "status": "unavailable" })),
        ),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::dotenv();
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();
    let config = Config::from_env().map_err(std::io::Error::other)?;
    let pool = PgPoolOptions::new()
        .max_connections(DB_POOL_MAX_CONNECTIONS)
        .acquire_timeout(DB_ACQUIRE_TIMEOUT)
        .idle_timeout(Some(DB_IDLE_TIMEOUT))
        .max_lifetime(Some(Duration::from_secs(1800)))
        .connect(&config.database_url)
        .await?;
    let authenticator = match (config.auth0_issuer, config.auth0_audience) {
        (Some(issuer), Some(audience)) => {
            Some(Authenticator::new(issuer, audience).map_err(std::io::Error::other)?)
        }
        _ => None,
    };
    let app = Router::new()
        .route("/health/live", get(health_live))
        .route("/health/ready", get(health_ready))
        .route("/api/v1/me", get(auth::me))
        .with_state((pool, authenticator));
    let listener = tokio::net::TcpListener::bind(&config.bind_address).await?;
    tracing::info!(address = %config.bind_address, "API listening");
    axum::serve(listener, app).await?;
    Ok(())
}
