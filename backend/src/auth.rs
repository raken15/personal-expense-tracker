use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header};
use reqwest::Client;
use serde::Deserialize;
use serde_json::Value;
use tokio::sync::{Mutex, RwLock};

use crate::account::VerifiedIdentity;

const JWKS_TTL: Duration = Duration::from_secs(3600);
const JWKS_MAX_BYTES: usize = 256 * 1024;

#[derive(Clone)]
pub struct Authenticator {
    issuer: String,
    audience: String,
    client: Client,
    keys: Arc<RwLock<CachedKeys>>,
    refresh_lock: Arc<Mutex<()>>,
}

#[derive(Default)]
struct CachedKeys {
    fetched_at: Option<Instant>,
    refreshed_at: Option<Instant>,
    keys: HashMap<String, DecodingKey>,
}

#[derive(Debug)]
pub enum AuthError {
    Invalid,
    Unavailable,
}

#[derive(Debug, Clone, Deserialize)]
struct Claims {
    sub: String,
    email: Option<String>,
}

impl Authenticator {
    pub fn new(issuer: String, audience: String) -> Result<Self, String> {
        let client = Client::builder()
            .timeout(Duration::from_secs(3))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| "could not initialize identity provider client".to_owned())?;
        Ok(Self {
            issuer,
            audience,
            client,
            keys: Arc::default(),
            refresh_lock: Arc::default(),
        })
    }

    async fn key(&self, kid: &str) -> Result<DecodingKey, AuthError> {
        {
            let cache = self.keys.read().await;
            if cache.fetched_at.is_some_and(|at| at.elapsed() < JWKS_TTL)
                && let Some(key) = cache.keys.get(kid)
            {
                return Ok(key.clone());
            }
            if cache
                .refreshed_at
                .is_some_and(|at| at.elapsed() < Duration::from_secs(30))
            {
                return Err(if cache.fetched_at.is_some() {
                    AuthError::Invalid
                } else {
                    AuthError::Unavailable
                });
            }
        }
        let _guard = self.refresh_lock.lock().await;
        {
            let cache = self.keys.read().await;
            if cache.fetched_at.is_some_and(|at| at.elapsed() < JWKS_TTL)
                && let Some(key) = cache.keys.get(kid)
            {
                return Ok(key.clone());
            }
            if cache
                .refreshed_at
                .is_some_and(|at| at.elapsed() < Duration::from_secs(30))
            {
                return Err(if cache.fetched_at.is_some() {
                    AuthError::Invalid
                } else {
                    AuthError::Unavailable
                });
            }
        }
        self.refresh_keys().await?;
        self.keys
            .read()
            .await
            .keys
            .get(kid)
            .cloned()
            .ok_or(AuthError::Invalid)
    }

    async fn refresh_keys(&self) -> Result<(), AuthError> {
        self.keys.write().await.refreshed_at = Some(Instant::now());
        let url = format!("{}.well-known/jwks.json", self.issuer);
        let response = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|_| AuthError::Unavailable)?;
        if !response.status().is_success() {
            return Err(AuthError::Unavailable);
        }
        if response
            .content_length()
            .is_some_and(|length| length > JWKS_MAX_BYTES as u64)
        {
            return Err(AuthError::Unavailable);
        }
        let mut response = response;
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|_| AuthError::Unavailable)? {
            if bytes.len() + chunk.len() > JWKS_MAX_BYTES {
                return Err(AuthError::Unavailable);
            }
            bytes.extend_from_slice(&chunk);
        }
        let document: Value = serde_json::from_slice(&bytes).map_err(|_| AuthError::Unavailable)?;
        let items = document
            .get("keys")
            .and_then(Value::as_array)
            .ok_or(AuthError::Unavailable)?;
        let mut keys = HashMap::new();
        for item in items {
            if item.get("kty").and_then(Value::as_str) != Some("RSA")
                || item
                    .get("use")
                    .and_then(Value::as_str)
                    .is_some_and(|u| u != "sig")
                || item
                    .get("alg")
                    .and_then(Value::as_str)
                    .is_some_and(|a| a != "RS256")
            {
                continue;
            }
            let (Some(kid), Some(n), Some(e)) = (
                item.get("kid").and_then(Value::as_str),
                item.get("n").and_then(Value::as_str),
                item.get("e").and_then(Value::as_str),
            ) else {
                continue;
            };
            if let Ok(key) = DecodingKey::from_rsa_components(n, e) {
                keys.insert(kid.to_owned(), key);
            }
        }
        if keys.is_empty() {
            return Err(AuthError::Unavailable);
        }
        let mut cache = self.keys.write().await;
        cache.keys = keys;
        cache.fetched_at = Some(Instant::now());
        Ok(())
    }

    pub async fn verify(&self, token: &str) -> Result<VerifiedIdentity, AuthError> {
        let header = decode_header(token).map_err(|_| AuthError::Invalid)?;
        if header.alg != Algorithm::RS256 {
            return Err(AuthError::Invalid);
        }
        let kid = header.kid.ok_or(AuthError::Invalid)?;
        let key = self.key(&kid).await?;
        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_issuer(&[self.issuer.as_str()]);
        validation.set_audience(&[self.audience.as_str()]);
        validation.validate_nbf = true;
        validation.leeway = 0;
        let data = decode::<Claims>(token, &key, &validation).map_err(|_| AuthError::Invalid)?;
        if data.claims.sub.trim().is_empty() {
            return Err(AuthError::Invalid);
        }
        Ok(VerifiedIdentity {
            subject: data.claims.sub,
            email: data.claims.email,
        })
    }

    pub fn issuer(&self) -> &str {
        &self.issuer
    }
}

#[cfg(test)]
#[path = "auth_tests.rs"]
mod tests;
