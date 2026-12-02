use axum::{
    body::{to_bytes, Body},
    http::{header, Request, StatusCode},
};
use flamebaze_auth::{
    create_router, store::AuthStore, AuthConfig, AuthState, GoogleJwksCache, JwtManager,
};
use tempfile::tempdir;
use tower::ServiceExt;

async fn setup_app() -> (axum::Router, AuthStore, tempfile::TempDir) {
    let dir = tempdir().expect("tempdir");
    let store = AuthStore::new(dir.path()).expect("auth store");
    let secret = store.get_or_create_jwt_secret().expect("jwt secret");
    let jwt = JwtManager::new(secret);

    store
        .register_app("1:100:web:abc", "demo-project", "fb_key_demo", "Demo App")
        .expect("register app");

    let state = AuthState {
        config: AuthConfig::default(),
        store: store.clone(),
        jwt,
        google_jwks: GoogleJwksCache::new(),
    };

    (create_router(state), store, dir)
}

async fn json_body(res: axum::response::Response) -> serde_json::Value {
    let bytes = to_bytes(res.into_body(), usize::MAX)
        .await
        .expect("read body");
    serde_json::from_slice(&bytes).expect("valid json")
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
    (status, json_body(res).await)
}

#[tokio::test]
async fn test_signup_duplicate_and_signin_errors() {
    let (app, _, _dir) = setup_app().await;

    // Weak password
    let (status, body) = post_json(
        &app,
        "/v1/accounts:signUp?key=fb_key_demo",
        serde_json::json!({
            "email": "bob@example.com",
            "password": "123",
            "returnSecureToken": true
        }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"]["message"]
        .as_str()
        .unwrap()
        .starts_with("WEAK_PASSWORD"));

    // Valid signup via connectAuthEmulator path
    let (status, body) = post_json(
        &app,
        "/identitytoolkit.googleapis.com/v1/accounts:signUp?key=fb_key_demo",
        serde_json::json!({
            "email": "Bob@Example.com",
            "password": "password123",
            "displayName": "Bob",
            "returnSecureToken": true
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["kind"], "identitytoolkit#SignupNewUserResponse");
    assert_eq!(body["email"], "bob@example.com");
    assert!(body["idToken"].as_str().unwrap().contains('.'));
    assert!(!body["refreshToken"].as_str().unwrap().is_empty());

    // Duplicate email
    let (status, body) = post_json(
        &app,
        "/v1/accounts:signUp?key=fb_key_demo",
        serde_json::json!({
            "email": "bob@example.com",
            "password": "password123",
            "returnSecureToken": true
        }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"]["message"], "EMAIL_EXISTS");

    // Wrong password
    let (status, body) = post_json(
        &app,
        "/v1/accounts:signInWithPassword?key=fb_key_demo",
        serde_json::json!({
            "email": "bob@example.com",
            "password": "wrongpassword",
            "returnSecureToken": true
        }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"]["message"], "INVALID_PASSWORD");

    // Unknown email
    let (status, body) = post_json(
        &app,
        "/v1/accounts:signInWithPassword?key=fb_key_demo",
        serde_json::json!({
            "email": "nobody@example.com",
            "password": "password123",
            "returnSecureToken": true
        }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"]["message"], "EMAIL_NOT_FOUND");

    // Valid sign-in
    let (status, body) = post_json(
        &app,
        "/v1/accounts:signInWithPassword?key=fb_key_demo",
        serde_json::json!({
            "email": "bob@example.com",
            "password": "password123",
            "returnSecureToken": true
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["kind"], "identitytoolkit#VerifyPasswordResponse");
    assert_eq!(body["registered"], true);
    assert_eq!(body["displayName"], "Bob");
}

#[tokio::test]
async fn test_password_reset_update_and_delete() {
    let (app, store, _dir) = setup_app().await;

    // 1. Sign up
    let (status, signup) = post_json(
        &app,
        "/v1/accounts:signUp?key=fb_key_demo",
        serde_json::json!({
            "email": "carol@example.com",
            "password": "initialPassword1",
            "returnSecureToken": true
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let uid = signup["localId"].as_str().unwrap().to_string();
    let old_refresh = signup["refreshToken"].as_str().unwrap().to_string();
    let id_token = signup["idToken"].as_str().unwrap().to_string();

    // 2. Update profile
    let (status, updated) = post_json(
        &app,
        "/v1/accounts:update?key=fb_key_demo",
        serde_json::json!({
            "idToken": id_token,
            "displayName": "Carol Updated",
            "photoUrl": "https://example.com/carol.png",
            "returnSecureToken": true
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["kind"], "identitytoolkit#SetAccountInfoResponse");
    assert_eq!(updated["displayName"], "Carol Updated");
    assert_eq!(updated["photoUrl"], "https://example.com/carol.png");

    // 3. Send OOB code endpoint
    let (status, oob_res) = post_json(
        &app,
        "/v1/accounts:sendOobCode?key=fb_key_demo",
        serde_json::json!({
            "requestType": "PASSWORD_RESET",
            "email": "carol@example.com"
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(oob_res["email"], "carol@example.com");

    // Issue a testable OOB code directly through the store
    let oob_code = store
        .issue_oob_code(
            "1:100:web:abc",
            &uid,
            "carol@example.com",
            "PASSWORD_RESET",
            3600,
        )
        .expect("issue oob code");

    // 4. Reset password with OOB code
    let (status, reset_res) = post_json(
        &app,
        "/v1/accounts:resetPassword?key=fb_key_demo",
        serde_json::json!({
            "oobCode": oob_code,
            "newPassword": "newPassword2"
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(reset_res["kind"], "identitytoolkit#ResetPasswordResponse");
    assert_eq!(reset_res["email"], "carol@example.com");

    // Old refresh token should be revoked
    let (status, _) = post_json(
        &app,
        "/v1/token?key=fb_key_demo",
        serde_json::json!({
            "grant_type": "refresh_token",
            "refresh_token": old_refresh
        }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Sign in with new password
    let (status, signin) = post_json(
        &app,
        "/v1/accounts:signInWithPassword?key=fb_key_demo",
        serde_json::json!({
            "email": "carol@example.com",
            "password": "newPassword2",
            "returnSecureToken": true
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let new_id_token = signin["idToken"].as_str().unwrap().to_string();

    // 5. Delete account
    let (status, del_res) = post_json(
        &app,
        "/v1/accounts:delete?key=fb_key_demo",
        serde_json::json!({
            "idToken": new_id_token
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(del_res["kind"], "identitytoolkit#DeleteAccountResponse");

    // Sign-in after delete fails
    let (status, err_body) = post_json(
        &app,
        "/v1/accounts:signInWithPassword?key=fb_key_demo",
        serde_json::json!({
            "email": "carol@example.com",
            "password": "newPassword2",
            "returnSecureToken": true
        }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(err_body["error"]["message"], "EMAIL_NOT_FOUND");
}
