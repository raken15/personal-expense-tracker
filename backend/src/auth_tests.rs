use std::{
    sync::{
        Arc,
        atomic::{AtomicU16, AtomicUsize, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use aws_lc_rs::{
    encoding::{AsDer, Pkcs8V1Der},
    rsa::{KeyPair, KeySize, PublicKeyComponents},
    signature::KeyPair as SigningKeyPair,
};
use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use serde_json::{Value, json};
use tokio::{net::TcpListener, sync::RwLock, task::JoinHandle};

use super::{AuthError, Authenticator};

struct SigningKey {
    private_der: Vec<u8>,
    jwk: Value,
}

fn signing_key(kid: &str) -> SigningKey {
    let pair = KeyPair::generate(KeySize::Rsa2048).expect("generate test RSA key");
    let pkcs8 = AsDer::<Pkcs8V1Der>::as_der(&pair)
        .expect("serialize test RSA key")
        .as_ref()
        .to_vec();
    let private_der = pkcs8_private_key(&pkcs8);
    let components: PublicKeyComponents<Vec<u8>> = pair.public_key().into();
    SigningKey {
        private_der,
        jwk: json!({
            "kty": "RSA",
            "use": "sig",
            "alg": "RS256",
            "kid": kid,
            "n": URL_SAFE_NO_PAD.encode(components.n),
            "e": URL_SAFE_NO_PAD.encode(components.e),
        }),
    }
}

fn pkcs8_private_key(pkcs8: &[u8]) -> Vec<u8> {
    fn item(input: &[u8], offset: usize) -> (u8, usize, usize) {
        let tag = input[offset];
        let first_length = input[offset + 1];
        let (length, content_start) = if first_length & 0x80 == 0 {
            (first_length as usize, offset + 2)
        } else {
            let count = (first_length & 0x7f) as usize;
            let mut length = 0;
            for byte in &input[offset + 2..offset + 2 + count] {
                length = (length << 8) | (*byte as usize);
            }
            (length, offset + 2 + count)
        };
        (tag, content_start, length)
    }

    let (sequence_tag, sequence_start, _) = item(pkcs8, 0);
    assert_eq!(sequence_tag, 0x30);
    let (_, version_start, version_length) = item(pkcs8, sequence_start);
    let (_, algorithm_start, algorithm_length) = item(pkcs8, version_start + version_length);
    let octet_offset = algorithm_start + algorithm_length;
    let (octet_tag, private_start, private_length) = item(pkcs8, octet_offset);
    assert_eq!(octet_tag, 0x04);
    pkcs8[private_start..private_start + private_length].to_vec()
}

fn mint_rs256(key: &SigningKey, kid: &str, claims: Value) -> String {
    let mut header = Header::new(Algorithm::RS256);
    header.kid = Some(kid.to_owned());
    encode(
        &header,
        &claims,
        &EncodingKey::from_rsa_der(&key.private_der),
    )
    .expect("sign test token")
}

fn mint_hs256(claims: Value) -> String {
    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(b"test-only-secret"),
    )
    .expect("sign HS256 test token")
}

fn valid_claims(issuer: &str, audience: &str, subject: &str) -> Value {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock after epoch")
        .as_secs();
    json!({
        "iss": issuer,
        "aud": audience,
        "exp": now + 300,
        "sub": subject,
    })
}

#[derive(Clone)]
struct MockJwks {
    document: Arc<RwLock<Value>>,
    status: Arc<AtomicU16>,
    requests: Arc<AtomicUsize>,
    delay_ms: Arc<AtomicUsize>,
}

async fn serve_jwks(State(state): State<MockJwks>) -> (StatusCode, Json<Value>) {
    state.requests.fetch_add(1, Ordering::Relaxed);
    let delay_ms = state.delay_ms.load(Ordering::Relaxed) as u64;
    if delay_ms > 0 {
        tokio::time::sleep(Duration::from_millis(delay_ms)).await;
    }
    let status = StatusCode::from_u16(state.status.load(Ordering::Relaxed))
        .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    (status, Json(state.document.read().await.clone()))
}

async fn start_jwks_server(keys: Vec<Value>) -> (String, MockJwks, JoinHandle<()>) {
    let state = MockJwks {
        document: Arc::new(RwLock::new(json!({ "keys": keys }))),
        status: Arc::new(AtomicU16::new(StatusCode::OK.as_u16())),
        requests: Arc::new(AtomicUsize::new(0)),
        delay_ms: Arc::new(AtomicUsize::new(0)),
    };
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind mock JWKS server");
    let address = listener.local_addr().expect("read mock server address");
    let app = Router::new()
        .route("/.well-known/jwks.json", get(serve_jwks))
        .with_state(state.clone());
    let task = tokio::spawn(async move {
        axum::serve(listener, app)
            .await
            .expect("serve mock JWKS server");
    });
    (format!("http://{address}/"), state, task)
}

fn authenticator(issuer: String) -> Authenticator {
    Authenticator::new(issuer, "https://expense-api.example".to_owned())
        .expect("create authenticator")
}

#[tokio::test]
async fn validates_rs256_and_rejects_invalid_claims_signature_and_algorithm() {
    let key = signing_key("current");
    let wrong_key = signing_key("wrong");
    let (issuer, server, task) = start_jwks_server(vec![key.jwk.clone()]).await;
    let audience = "https://expense-api.example";
    let auth = authenticator(issuer.clone());
    let good_claims = valid_claims(&issuer, audience, "auth0|subject-1");

    let verified = auth
        .verify(&mint_rs256(&key, "current", good_claims.clone()))
        .await
        .expect("valid token accepted");
    assert_eq!(verified.subject, "auth0|subject-1");
    assert_eq!(verified.email, None, "email is optional");

    let wrong_issuer = {
        let mut claims = good_claims.clone();
        claims["iss"] = json!("https://wrong-issuer.example/");
        mint_rs256(&key, "current", claims)
    };
    let wrong_audience = {
        let mut claims = good_claims.clone();
        claims["aud"] = json!("https://other-api.example");
        mint_rs256(&key, "current", claims)
    };
    let expired = {
        let mut claims = good_claims.clone();
        claims["exp"] = json!(1);
        mint_rs256(&key, "current", claims)
    };
    let not_yet_valid = {
        let mut claims = good_claims.clone();
        claims["nbf"] = json!(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system clock after epoch")
                .as_secs()
                + 300
        );
        mint_rs256(&key, "current", claims)
    };
    let empty_subject = {
        let mut claims = good_claims.clone();
        claims["sub"] = json!("  ");
        mint_rs256(&key, "current", claims)
    };
    let missing_subject = {
        let mut claims = good_claims.clone();
        claims.as_object_mut().expect("object claims").remove("sub");
        mint_rs256(&key, "current", claims)
    };
    let invalid_signature = mint_rs256(&wrong_key, "current", good_claims.clone());
    let wrong_algorithm = mint_hs256(good_claims);

    for token in [
        wrong_issuer,
        wrong_audience,
        expired,
        not_yet_valid,
        empty_subject,
        missing_subject,
        invalid_signature,
        wrong_algorithm,
    ] {
        assert!(matches!(auth.verify(&token).await, Err(AuthError::Invalid)));
    }
    assert_eq!(server.requests.load(Ordering::Relaxed), 1);
    task.abort();
}

#[tokio::test]
async fn concurrent_initial_verification_waits_for_one_jwks_fetch() {
    let key = signing_key("current");
    let (issuer, server, task) = start_jwks_server(vec![key.jwk.clone()]).await;
    server.delay_ms.store(50, Ordering::Relaxed);
    let auth = authenticator(issuer.clone());
    let token = mint_rs256(
        &key,
        "current",
        valid_claims(&issuer, "https://expense-api.example", "auth0|subject"),
    );

    let (first, second, third) = tokio::join!(
        auth.verify(&token),
        auth.verify(&token),
        auth.verify(&token)
    );

    first.expect("first concurrent token accepted");
    second.expect("second concurrent token accepted");
    third.expect("third concurrent token accepted");
    assert_eq!(server.requests.load(Ordering::Relaxed), 1);
    task.abort();
}

#[tokio::test]
async fn refreshes_unknown_key_once_and_keeps_rotation_overlap_keys() {
    let old_key = signing_key("old");
    let new_key = signing_key("new");
    let (issuer, server, task) = start_jwks_server(vec![old_key.jwk.clone()]).await;
    let auth = authenticator(issuer.clone());
    let audience = "https://expense-api.example";
    let old_token = mint_rs256(
        &old_key,
        "old",
        valid_claims(&issuer, audience, "auth0|old"),
    );
    auth.verify(&old_token)
        .await
        .expect("old key token accepted");
    assert_eq!(server.requests.load(Ordering::Relaxed), 1);

    *server.document.write().await = json!({ "keys": [old_key.jwk.clone(), new_key.jwk.clone()] });
    {
        let mut cache = auth.keys.write().await;
        cache.refreshed_at = Some(Instant::now() - Duration::from_secs(31));
    }
    let new_token = mint_rs256(
        &new_key,
        "new",
        valid_claims(&issuer, audience, "auth0|new"),
    );
    auth.verify(&new_token)
        .await
        .expect("unknown key should refresh JWKS and retry");
    assert_eq!(server.requests.load(Ordering::Relaxed), 2);
    auth.verify(&old_token)
        .await
        .expect("old key remains valid during rotation overlap");
    assert_eq!(server.requests.load(Ordering::Relaxed), 2);
    task.abort();
}

#[tokio::test]
async fn reports_provider_unavailable_when_jwks_cannot_be_resolved() {
    let key = signing_key("current");
    let (issuer, server, task) = start_jwks_server(vec![key.jwk.clone()]).await;
    server.status.store(503, Ordering::Relaxed);
    let auth = authenticator(issuer.clone());
    let token = mint_rs256(
        &key,
        "current",
        valid_claims(&issuer, "https://expense-api.example", "auth0|subject"),
    );
    assert!(matches!(
        auth.verify(&token).await,
        Err(AuthError::Unavailable)
    ));
    task.abort();
}
