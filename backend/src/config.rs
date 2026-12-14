use std::{env, time::Duration};

#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub bind_address: String,
    pub auth0_issuer: Option<String>,
    pub auth0_audience: Option<String>,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let database_url = env::var("DATABASE_URL")
            .map_err(|_| "DATABASE_URL must be set to the runtime database URL".to_owned())?;
        let auth0_issuer = env::var("AUTH0_ISSUER").ok();
        let auth0_audience = env::var("AUTH0_AUDIENCE").ok();
        if auth0_issuer.is_some() != auth0_audience.is_some() {
            return Err("AUTH0_ISSUER and AUTH0_AUDIENCE must be set together".to_owned());
        }
        if let Some(issuer) = &auth0_issuer {
            if !issuer.starts_with("https://") || !issuer.ends_with('/') {
                return Err("AUTH0_ISSUER must be an HTTPS issuer URL ending in '/'".to_owned());
            }
        }
        Ok(Self {
            database_url,
            bind_address: env::var("API_BIND_ADDRESS").unwrap_or_else(|_| "127.0.0.1:3000".into()),
            auth0_issuer,
            auth0_audience,
        })
    }
}

pub const DB_POOL_MAX_CONNECTIONS: u32 = 8;
pub const DB_ACQUIRE_TIMEOUT: Duration = Duration::from_secs(3);
pub const DB_IDLE_TIMEOUT: Duration = Duration::from_secs(300);
