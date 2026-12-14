use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header::AUTHORIZATION},
    response::IntoResponse,
};
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{PgPool, Row};
use tokio::sync::{Mutex, RwLock};
use uuid::Uuid;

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

#[derive(Debug, Deserialize)]
struct Claims {
    sub: String,
    email: Option<String>,
}

#[derive(Serialize)]
struct Me {
    id: Uuid,
    email: Option<String>,
    status: &'static str,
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
            if cache.fetched_at.is_some_and(|at| at.elapsed() < JWKS_TTL) {
                if let Some(key) = cache.keys.get(kid) {
                    return Ok(key.clone());
                }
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
            if cache.fetched_at.is_some_and(|at| at.elapsed() < JWKS_TTL) {
                if let Some(key) = cache.keys.get(kid) {
                    return Ok(key.clone());
                }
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

    async fn verify(&self, token: &str) -> Result<Claims, AuthError> {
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
        Ok(data.claims)
    }
}

pub async fn me(
    State((pool, authenticator)): State<(PgPool, Option<Authenticator>)>,
    headers: HeaderMap,
) -> impl IntoResponse {
    let Some(authenticator) = authenticator else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({"error":"authentication is not configured"})),
        )
            .into_response();
    };
    let Some(token) = headers
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
    else {
        return (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({"error":"unauthorized"})),
        )
            .into_response();
    };
    let claims = match authenticator.verify(token).await {
        Ok(claims) => claims,
        Err(AuthError::Invalid) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({"error":"unauthorized"})),
            )
                .into_response();
        }
        Err(AuthError::Unavailable) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(serde_json::json!({"error":"identity provider unavailable"})),
            )
                .into_response();
        }
    };
    match resolve_user(&pool, &authenticator.issuer, &claims).await {
        Ok(Some(user)) => (StatusCode::OK, Json(serde_json::json!(user))).into_response(),
        Ok(None) => (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({"error":"account disabled"})),
        )
            .into_response(),
        Err(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({"error":"account service unavailable"})),
        )
            .into_response(),
    }
}

async fn resolve_user(
    pool: &PgPool,
    issuer: &str,
    claims: &Claims,
) -> Result<Option<Me>, sqlx::Error> {
    let existing = sqlx::query("SELECT u.id, u.email_normalized, u.status FROM app_users u JOIN external_identities i ON i.user_id=u.id WHERE i.issuer=$1 AND i.subject=$2")
        .bind(issuer).bind(&claims.sub).fetch_optional(pool).await?;
    let row = if let Some(row) = existing {
        row
    } else {
        let user_id = Uuid::new_v4();
        let identity_id = Uuid::new_v4();
        let email = claims
            .email
            .as_deref()
            .map(|v| v.trim().to_lowercase())
            .filter(|v| !v.is_empty());
        let mut tx = pool.begin().await?;
        let user_insert =
            sqlx::query("INSERT INTO app_users (id, email_normalized) VALUES ($1, $2)")
                .bind(user_id)
                .bind(&email)
                .execute(&mut *tx)
                .await;
        if let Err(error) = user_insert {
            let email_collision = error
                .as_database_error()
                .and_then(|error| error.constraint())
                == Some("app_users_email_normalized_key");
            if !email_collision || email.is_none() {
                return Err(error);
            }
            sqlx::query("INSERT INTO app_users (id) VALUES ($1)")
                .bind(user_id)
                .execute(&mut *tx)
                .await?;
        }
        let created = sqlx::query("INSERT INTO external_identities (id,user_id,issuer,subject) VALUES ($1,$2,$3,$4) ON CONFLICT (issuer,subject) DO NOTHING RETURNING user_id")
            .bind(identity_id).bind(user_id).bind(issuer).bind(&claims.sub).fetch_optional(&mut *tx).await?;
        if created.is_some() {
            tx.commit().await?;
        } else {
            tx.rollback().await?;
            return Box::pin(resolve_user(pool, issuer, claims)).await;
        }
        sqlx::query("SELECT id, email_normalized, status FROM app_users WHERE id=$1")
            .bind(user_id)
            .fetch_one(pool)
            .await?
    };
    let active: bool = row.try_get::<String, _>("status")? == "active";
    if !active {
        return Ok(None);
    }
    Ok(Some(Me {
        id: row.try_get("id")?,
        email: row.try_get("email_normalized")?,
        status: "active",
    }))
}
