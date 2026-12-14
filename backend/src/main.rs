use personal_expense_tracker_api::{
    api::{self, AppState},
    auth::Authenticator,
    config::{Config, DB_ACQUIRE_TIMEOUT, DB_IDLE_TIMEOUT, DB_POOL_MAX_CONNECTIONS},
};
use sqlx::postgres::PgPoolOptions;
use std::{net::SocketAddr, time::Duration};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::dotenv();
    tracing_subscriber::fmt()
        .json()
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
    let authenticator = match (config.auth0_issuer.clone(), config.auth0_audience.clone()) {
        (Some(issuer), Some(audience)) => Some(Authenticator::new(issuer, audience)?),
        _ => None,
    };
    let app_state = AppState::new(pool, authenticator, &config);
    let app = api::router(app_state, config.allowed_origins.clone());
    let listener = tokio::net::TcpListener::bind(&config.bind_address).await?;
    tracing::info!(address = %config.bind_address, "API listening");
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;
    Ok(())
}
