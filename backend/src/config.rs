use std::{env, time::Duration};

use axum::http::HeaderValue;

#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub bind_address: String,
    pub auth0_issuer: Option<String>,
    pub auth0_audience: Option<String>,
    pub allowed_origins: Vec<HeaderValue>,
    pub request_limit_per_minute: u32,
    pub write_limit_per_minute: u32,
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
        if let Some(issuer) = &auth0_issuer
            && (!issuer.starts_with("https://") || !issuer.ends_with('/'))
        {
            return Err("AUTH0_ISSUER must be an HTTPS issuer URL ending in '/'".to_owned());
        }
        let allowed_origins =
            parse_allowed_origins(&env::var("API_ALLOWED_ORIGINS").unwrap_or_default())?;
        let request_limit_per_minute = positive_limit("API_RATE_LIMIT_PER_MINUTE", 120)?;
        let write_limit_per_minute = positive_limit("API_WRITE_RATE_LIMIT_PER_MINUTE", 30)?;
        Ok(Self {
            database_url,
            bind_address: env::var("API_BIND_ADDRESS").unwrap_or_else(|_| "127.0.0.1:3000".into()),
            auth0_issuer,
            auth0_audience,
            allowed_origins,
            request_limit_per_minute,
            write_limit_per_minute,
        })
    }
}

fn parse_allowed_origins(value: &str) -> Result<Vec<HeaderValue>, String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|origin| !origin.is_empty())
        .map(|origin| {
            let without_scheme = origin
                .strip_prefix("https://")
                .or_else(|| origin.strip_prefix("http://"));
            let Some(authority) = without_scheme else {
                return Err("API_ALLOWED_ORIGINS must contain explicit HTTP(S) origins".to_owned());
            };
            if authority.is_empty()
                || authority.contains(['/', '?', '#', '@'])
                || origin.contains('*')
            {
                return Err(
                    "API_ALLOWED_ORIGINS must contain origins without paths or credentials"
                        .to_owned(),
                );
            }
            HeaderValue::from_str(origin)
                .map_err(|_| "API_ALLOWED_ORIGINS contains an invalid origin".to_owned())
        })
        .collect()
}

fn positive_limit(name: &str, default: u32) -> Result<u32, String> {
    let Ok(value) = env::var(name) else {
        return Ok(default);
    };
    let parsed = value
        .parse::<u32>()
        .map_err(|_| format!("{name} must be a positive integer"))?;
    if parsed == 0 {
        return Err(format!("{name} must be a positive integer"));
    }
    Ok(parsed)
}

pub const DB_POOL_MAX_CONNECTIONS: u32 = 8;
pub const DB_ACQUIRE_TIMEOUT: Duration = Duration::from_secs(3);
pub const DB_IDLE_TIMEOUT: Duration = Duration::from_secs(300);

#[cfg(test)]
mod tests {
    use super::parse_allowed_origins;

    #[test]
    fn origin_configuration_is_explicit_and_rejects_paths() {
        assert!(parse_allowed_origins("https://app.example, http://localhost:5173").is_ok());
        assert!(parse_allowed_origins("").unwrap().is_empty());
        assert!(parse_allowed_origins("*").is_err());
        assert!(parse_allowed_origins("https://*.example.test").is_err());
        assert!(parse_allowed_origins("https://app.example/private").is_err());
        assert!(parse_allowed_origins("https://app.example/").is_err());
        assert!(parse_allowed_origins("https://user@app.example").is_err());
    }
}
