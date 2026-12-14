use axum::{
    body::{Body, to_bytes},
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use sqlx::postgres::PgPoolOptions;
use std::time::Duration;
use tower::ServiceExt;

use super::{AppState, BODY_LIMIT_BYTES, parse_bearer_token, router};
use crate::{auth::Authenticator, config::Config};

fn test_router(request_limit_per_minute: u32) -> axum::Router {
    let pool = PgPoolOptions::new()
        .acquire_timeout(Duration::from_millis(100))
        .connect_lazy("postgres://tester:tester@127.0.0.1:1/test")
        .expect("valid lazy pool URL");
    let config = Config {
        database_url: String::new(),
        bind_address: "127.0.0.1:3000".to_owned(),
        auth0_issuer: None,
        auth0_audience: None,
        allowed_origins: Vec::new(),
        request_limit_per_minute,
        write_limit_per_minute: 1,
    };
    router(AppState::new(pool, None, &config), Vec::new())
}

fn configured_auth_router(request_limit_per_minute: u32) -> axum::Router {
    let pool = PgPoolOptions::new()
        .acquire_timeout(Duration::from_millis(100))
        .connect_lazy("postgres://tester:tester@127.0.0.1:1/test")
        .expect("valid lazy pool URL");
    let issuer = "https://issuer.example/".to_owned();
    let config = Config {
        database_url: String::new(),
        bind_address: "127.0.0.1:3000".to_owned(),
        auth0_issuer: Some(issuer.clone()),
        auth0_audience: Some("https://api.example".to_owned()),
        allowed_origins: Vec::new(),
        request_limit_per_minute,
        write_limit_per_minute: 1,
    };
    let authenticator = Some(Authenticator::new(issuer, "https://api.example".to_owned()).unwrap());
    router(AppState::new(pool, authenticator, &config), Vec::new())
}

fn request(method: &str, uri: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .extension(ConnectInfo(
            "127.0.0.1:4100".parse::<std::net::SocketAddr>().unwrap(),
        ))
        .body(Body::empty())
        .unwrap()
}

async fn body_json(response: axum::response::Response) -> serde_json::Value {
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn request_ids_are_returned_and_auth_errors_use_problem_details() {
    let app = configured_auth_router(120);
    let live = app
        .clone()
        .oneshot(request("GET", "/health/live"))
        .await
        .unwrap();
    assert_eq!(live.status(), StatusCode::OK);
    assert!(live.headers().contains_key("x-request-id"));

    let unauthorized = app.oneshot(request("GET", "/api/v1/me")).await.unwrap();
    assert_eq!(unauthorized.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        unauthorized.headers()[header::CONTENT_TYPE],
        "application/problem+json"
    );
    let request_id = unauthorized.headers()["x-request-id"]
        .to_str()
        .unwrap()
        .to_owned();
    let problem = body_json(unauthorized).await;
    assert_eq!(problem["status"], 401);
    assert_eq!(problem["code"], "unauthorized");
    assert_eq!(problem["request_id"], request_id);
}

#[tokio::test]
async fn readiness_failure_is_a_problem_response() {
    let response = test_router(120)
        .oneshot(request("GET", "/health/ready"))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "application/problem+json"
    );
    assert_eq!(body_json(response).await["code"], "service_unavailable");
}

#[tokio::test]
async fn cors_allows_only_configured_origins_and_preflights() {
    let pool = PgPoolOptions::new()
        .acquire_timeout(Duration::from_millis(100))
        .connect_lazy("postgres://tester:tester@127.0.0.1:1/test")
        .unwrap();
    let config = Config {
        database_url: String::new(),
        bind_address: "127.0.0.1:3000".to_owned(),
        auth0_issuer: None,
        auth0_audience: None,
        allowed_origins: Vec::new(),
        request_limit_per_minute: 120,
        write_limit_per_minute: 30,
    };
    let app = router(
        AppState::new(pool, None, &config),
        vec!["http://localhost:5173".parse().unwrap()],
    );
    let allowed = Request::builder()
        .method("OPTIONS")
        .uri("/api/v1/me")
        .header(header::ORIGIN, "http://localhost:5173")
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, "GET")
        .body(Body::empty())
        .unwrap();
    let allowed = app.clone().oneshot(allowed).await.unwrap();
    assert_eq!(allowed.status(), StatusCode::OK);
    assert_eq!(
        allowed.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN],
        "http://localhost:5173"
    );
    assert!(
        !allowed
            .headers()
            .contains_key(header::ACCESS_CONTROL_ALLOW_CREDENTIALS)
    );

    let disallowed = Request::builder()
        .method("OPTIONS")
        .uri("/api/v1/me")
        .header(header::ORIGIN, "https://untrusted.example")
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, "GET")
        .body(Body::empty())
        .unwrap();
    let disallowed = app.oneshot(disallowed).await.unwrap();
    assert!(
        !disallowed
            .headers()
            .contains_key(header::ACCESS_CONTROL_ALLOW_ORIGIN)
    );
}

#[tokio::test]
async fn body_limit_accepts_exact_limit_and_returns_problem_over_limit() {
    let app = test_router(120);
    let exact = format!("\"{}\"", "a".repeat(BODY_LIMIT_BYTES - 2));
    assert_eq!(exact.len(), BODY_LIMIT_BYTES);
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/__test/body")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(exact))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);

    let oversized = format!("\"{}\"", "a".repeat(BODY_LIMIT_BYTES - 1));
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/__test/body")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(oversized))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "application/problem+json"
    );
    assert_eq!(body_json(response).await["code"], "payload_too_large");
}

#[tokio::test]
async fn ip_limit_returns_problem_and_retry_after() {
    let app = configured_auth_router(1);
    let first = app
        .clone()
        .oneshot(request("GET", "/api/v1/me"))
        .await
        .unwrap();
    assert_eq!(first.status(), StatusCode::UNAUTHORIZED);
    let limited = app.oneshot(request("GET", "/api/v1/me")).await.unwrap();
    assert_eq!(limited.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(limited.headers().contains_key(header::RETRY_AFTER));
    assert_eq!(body_json(limited).await["code"], "rate_limited");
}

#[test]
fn bearer_scheme_is_case_insensitive_and_rejects_empty_tokens() {
    assert_eq!(parse_bearer_token("Bearer token"), Some("token"));
    assert_eq!(parse_bearer_token("bEaReR token"), Some("token"));
    assert_eq!(parse_bearer_token("Basic token"), None);
    assert_eq!(parse_bearer_token("Bearer  "), None);
}
