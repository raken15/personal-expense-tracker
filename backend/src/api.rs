use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    time::Instant,
};

use axum::{
    Json, Router,
    body::Body,
    extract::{ConnectInfo, State},
    http::{HeaderValue, Method, Request, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use tower_http::cors::CorsLayer;
use uuid::Uuid;

use crate::{
    account::{self, Account},
    auth::{AuthError, Authenticator},
    category,
    config::Config,
    problem::{self, REQUEST_ID_HEADER},
    rate_limit::RateLimiter,
    summary, transaction,
};

const BODY_LIMIT_BYTES: usize = 64 * 1024;

#[derive(Clone)]
pub struct AppState {
    pool: sqlx::PgPool,
    authenticator: Option<Authenticator>,
    limiter: RateLimiter,
    request_limit_per_minute: u32,
    write_limit_per_minute: u32,
}

impl AppState {
    pub fn new(pool: sqlx::PgPool, authenticator: Option<Authenticator>, config: &Config) -> Self {
        Self {
            pool,
            authenticator,
            limiter: RateLimiter::default(),
            request_limit_per_minute: config.request_limit_per_minute,
            write_limit_per_minute: config.write_limit_per_minute,
        }
    }

    pub(crate) fn pool(&self) -> &sqlx::PgPool {
        &self.pool
    }
}

pub fn router(state: AppState, allowed_origins: Vec<HeaderValue>) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(allowed_origins)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE])
        .expose_headers([REQUEST_ID_HEADER]);

    let api = Router::new()
        .route("/me", get(me))
        .route("/categories", get(category::list).post(category::create))
        .route(
            "/categories/{id}",
            axum::routing::patch(category::update).delete(category::delete),
        )
        .route(
            "/transactions",
            get(transaction::list).post(transaction::create),
        )
        .route(
            "/transactions/{id}",
            get(transaction::get)
                .patch(transaction::update)
                .delete(transaction::delete),
        )
        .route("/reports/summary", get(summary::get))
        .route_layer(middleware::from_fn_with_state(state.clone(), authenticate));

    #[cfg(test)]
    let api = api.route("/__test/body", axum::routing::post(test_body));

    Router::new()
        .route("/health/live", get(health_live))
        .route("/health/ready", get(health_ready))
        .nest("/api/v1", api)
        .with_state(state)
        .layer(axum::extract::DefaultBodyLimit::max(BODY_LIMIT_BYTES))
        .layer(cors)
        .layer(middleware::from_fn(request_context))
}

async fn request_context(request: Request<Body>, next: Next) -> Response {
    let request_id = Uuid::new_v4();
    let started = Instant::now();
    let method = request.method().clone();
    let route = request
        .extensions()
        .get::<axum::extract::MatchedPath>()
        .map(|path| path.as_str().to_owned())
        .unwrap_or_else(|| "unmatched".to_owned());
    let mut response = next.run(request).await;
    response = problem::into_problem(response, request_id);
    tracing::info!(
        request_id = %request_id,
        method = %method,
        route = %route,
        status = response.status().as_u16(),
        duration_ms = started.elapsed().as_millis() as u64,
        "request completed"
    );
    response
}

async fn health_live() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
}

async fn health_ready(State(state): State<AppState>) -> impl IntoResponse {
    match sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&state.pool)
        .await
    {
        Ok(_) => (
            StatusCode::OK,
            Json(serde_json::json!({ "status": "ready" })),
        )
            .into_response(),
        Err(_) => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}

async fn authenticate(
    State(state): State<AppState>,
    mut request: Request<Body>,
    next: Next,
) -> Response {
    let is_write = !matches!(
        *request.method(),
        Method::GET | Method::HEAD | Method::OPTIONS
    );
    let peer = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ConnectInfo(address)| address.ip())
        .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED));
    if let Some(retry_after) = state.limiter.check_ip(
        peer,
        is_write,
        state.request_limit_per_minute,
        state.write_limit_per_minute,
    ) {
        return too_many_requests(retry_after);
    }

    let Some(authenticator) = state.authenticator.as_ref() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let token = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(parse_bearer_token);
    let Some(token) = token else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let identity = match authenticator.verify(token).await {
        Ok(identity) => identity,
        Err(AuthError::Invalid) => return StatusCode::UNAUTHORIZED.into_response(),
        Err(AuthError::Unavailable) => return StatusCode::SERVICE_UNAVAILABLE.into_response(),
    };
    let account = match account::resolve_user(&state.pool, authenticator.issuer(), &identity).await
    {
        Ok(Some(account)) => account,
        Ok(None) => return StatusCode::FORBIDDEN.into_response(),
        Err(_) => return StatusCode::SERVICE_UNAVAILABLE.into_response(),
    };
    if let Some(retry_after) = state.limiter.check_user(
        account.id,
        is_write,
        state.request_limit_per_minute,
        state.write_limit_per_minute,
    ) {
        return too_many_requests(retry_after);
    }
    request.extensions_mut().insert(account);
    next.run(request).await
}

fn parse_bearer_token(value: &str) -> Option<&str> {
    let (scheme, token) = value.split_once(' ')?;
    if scheme.eq_ignore_ascii_case("bearer") && !token.trim().is_empty() {
        Some(token.trim())
    } else {
        None
    }
}

fn too_many_requests(retry_after: u64) -> Response {
    let mut response = StatusCode::TOO_MANY_REQUESTS.into_response();
    if let Ok(value) = retry_after.to_string().parse() {
        response.headers_mut().insert(header::RETRY_AFTER, value);
    }
    response
}

async fn me(axum::Extension(account): axum::Extension<Account>) -> Json<Account> {
    Json(account)
}

#[cfg(test)]
async fn test_body(Json(value): Json<serde_json::Value>) -> Json<serde_json::Value> {
    Json(value)
}

#[cfg(test)]
#[path = "api_tests.rs"]
mod tests;
