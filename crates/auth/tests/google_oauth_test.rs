use axum::{
    body::{to_bytes, Body},
    http::{header, Request, StatusCode},
};
use flamebaze_auth::{
    create_router, store::AuthStore, AuthConfig, AuthState, GoogleJwksCache, JwtManager,
};
use std::time::{SystemTime, UNIX_EPOCH};
use tempfile::tempdir;
use tower::ServiceExt;

fn b64url(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    let mut i = 0;
    while i < data.len() {
        let b0 = data[i] as u32;
        let b1 = if i + 1 < data.len() {
            data[i + 1] as u32
        } else {
            0
        };
        let b2 = if i + 2 < data.len() {
            data[i + 2] as u32
        } else {
            0
        };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3f) as usize] as char);
        if i + 1 < data.len() {
            out.push(TABLE[((triple >> 6) & 0x3f) as usize] as char);
        }
        if i + 2 < data.len() {
            out.push(TABLE[(triple & 0x3f) as usize] as char);
        }
        i += 3;
    }
    out
}

fn mock_google_jwt(aud: &str, sub: &str, email: &str, exp: u64) -> String {
    let header = serde_json::json!({ "alg": "none", "typ": "JWT" });
    let claims = serde_json::json!({
        "iss": "https://accounts.google.com",
        "aud": aud,
        "sub": sub,
        "email": email,
        "email_verified": true,
        "name": "Google User",
        "picture": "https://example.com/avatar.png",
        "exp": exp,
    });
    format!(
        "{}.{}.mock_sig",
        b64url(header.to_string().as_bytes()),
        b64url(claims.to_string().as_bytes())
    )
}

async fn setup_oauth_app(allow_mock_oauth: bool) -> (axum::Router, AuthStore, tempfile::TempDir) {
    let dir = tempdir().expect("tempdir");
    let store = AuthStore::new(dir.path()).expect("auth store");
    let secret = store.get_or_create_jwt_secret().expect("jwt secret");
    let jwt = JwtManager::new(secret);

    store
        .register_app("1:100:web:abc", "demo-project", "fb_key_demo", "Demo App")
        .expect("register app");

    let cfg = AuthConfig {
        allow_mock_oauth,
        ..AuthConfig::default()
    };

    let state = AuthState {
        config: cfg,
        store: store.clone(),
        jwt,
        google_jwks: GoogleJwksCache::new(),
    };

    (create_router(state), store, dir)
}

async fn post_json(
    app: &axum::Router,
    uri: &str,
    body: serde_json::Value,
) -> (StatusCode, serde_json::Value) {
    let req = Request::builder()
        .method("POST")
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

#[tokio::test]
async fn test_google_oauth_disabled_and_invalid_token_rejected() {
    let (app, store, _dir) = setup_oauth_app(false).await;

    // Disabled by default -> OPERATION_NOT_ALLOWED
    let (status, body) = post_json(
        &app,
        "/v1/accounts:createAuthUri?key=fb_key_demo",
        serde_json::json!({
            "continueUri": "http://localhost:3000",
            "providerId": "google.com"
        }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"]["message"], "OPERATION_NOT_ALLOWED");

    // Enable Google OAuth
    store
        .set_google_oauth_config(
            "1:100:web:abc",
            true,
            "google-client-123",
            "google-secret-456",
        )
        .expect("set google config");

    // With allow_mock_oauth = false, unsigned mock token must be rejected
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let token = mock_google_jwt("google-client-123", "g_sub_1", "g@example.com", now + 3600);
    let (status, body) = post_json(
        &app,
        "/v1/accounts:signInWithIdp?key=fb_key_demo",
        serde_json::json!({
            "requestUri": "http://localhost",
            "returnSecureToken": true,
            "postBody": format!("id_token={}&providerId=google.com", token),
        }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"]["message"]
        .as_str()
        .unwrap()
        .starts_with("INVALID_IDP_RESPONSE"));
}

#[tokio::test]
async fn test_google_oauth_new_user_existing_user_and_account_linking() {
    let (app, store, _dir) = setup_oauth_app(true).await;

    store
        .set_google_oauth_config(
            "1:100:web:abc",
            true,
            "google-client-123",
            "google-secret-456",
        )
        .expect("set google config");

    // 1. createAuthUri
    let (status, uri_res) = post_json(
        &app,
        "/identitytoolkit.googleapis.com/v1/accounts:createAuthUri?key=fb_key_demo",
        serde_json::json!({
            "identifier": "alice@example.com",
            "continueUri": "http://localhost:4200/callback",
            "providerId": "google.com"
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(uri_res["kind"], "identitytoolkit#CreateAuthUriResponse");
    assert_eq!(uri_res["providerId"], "google.com");
    assert!(uri_res["authUri"]
        .as_str()
        .unwrap()
        .contains("client_id=google-client-123"));

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    // 2. Audience mismatch rejected
    let bad_aud_token = mock_google_jwt("wrong-client", "g_sub_1", "g@example.com", now + 3600);
    let (status, body) = post_json(
        &app,
        "/v1/accounts:signInWithIdp?key=fb_key_demo",
        serde_json::json!({
            "requestUri": "http://localhost",
            "returnSecureToken": true,
            "postBody": format!("id_token={}&providerId=google.com", bad_aud_token),
        }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"]["message"]
        .as_str()
        .unwrap()
        .contains("Audience mismatch"));

    // 3. New user created via signInWithIdp
    let good_token = mock_google_jwt("google-client-123", "g_sub_1", "g@example.com", now + 3600);
    let (status, first) = post_json(
        &app,
        "/identitytoolkit.googleapis.com/v1/accounts:signInWithIdp?key=fb_key_demo",
        serde_json::json!({
            "requestUri": "http://localhost",
            "returnSecureToken": true,
            "postBody": format!("&id_token={}&access_token=ya29.test&providerId=google.com", good_token),
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(first["providerId"], "google.com");
    assert_eq!(first["email"], "g@example.com");
    assert_eq!(first["emailVerified"], true);
    assert_eq!(first["fullName"], "Google User");
    assert_eq!(first["isNewUser"], true);
    let local_id = first["localId"].as_str().unwrap().to_string();

    // 4. Existing user sign-in returns isNewUser = false and same localId
    let (status, second) = post_json(
        &app,
        "/v1/accounts:signInWithIdp?key=fb_key_demo",
        serde_json::json!({
            "requestUri": "http://localhost",
            "returnSecureToken": true,
            "postBody": format!("id_token={}&providerId=google.com", good_token),
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(second["localId"], local_id);
    assert_eq!(second["isNewUser"], false);

    // 5. OAuth callback helper
    let cb_req = Request::builder()
        .method("GET")
        .uri("/__/auth/handler?code=auth_code_123&state=xyz&key=fb_key_demo")
        .body(Body::empty())
        .unwrap();
    let cb_res = app.oneshot(cb_req).await.unwrap();
    assert_eq!(cb_res.status(), StatusCode::OK);
}
