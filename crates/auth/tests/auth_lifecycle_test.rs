use axum::{
    body::{to_bytes, Body},
    http::{header, Request, StatusCode},
};
use flamebaze_auth::{
    create_router,
    store::{AuthStore, AuthUser},
    AuthConfig, AuthState, GoogleJwksCache, JwtManager,
};
use tempfile::tempdir;
use tower::ServiceExt;

async fn setup_test_app() -> (
    axum::Router,
    AuthStore,
    JwtManager,
    tempfile::TempDir,
    AuthUser,
) {
    let dir = tempdir().expect("tempdir");
    let store = AuthStore::new(dir.path()).expect("auth store");
    let secret = store.get_or_create_jwt_secret().expect("jwt secret");
    let jwt = JwtManager::new(secret);

    store
        .register_app("1:100:web:abc", "demo-project", "fb_key_demo", "Demo App")
        .expect("register app");
    store
        .register_app(
            "1:200:web:xyz",
            "other-project",
            "fb_key_other",
            "Other App",
        )
        .expect("register other app");

    let user = AuthUser {
        uid: "uid_alice_001".to_string(),
        app_id: "1:100:web:abc".to_string(),
        email: Some("alice@example.com".to_string()),
        email_verified: true,
        phone_number: None,
        display_name: Some("Alice".to_string()),
        photo_url: None,
        providers: vec!["password".to_string()],
        disabled: false,
        valid_since: "1700000000".to_string(),
        created_at: "1700000000".to_string(),
        last_login_at: Some("1700000100".to_string()),
        custom_claims: serde_json::Map::new(),
    };
    store.upsert_user(&user).expect("upsert user");

    let state = AuthState {
        config: AuthConfig::default(),
        store: store.clone(),
        jwt: jwt.clone(),
        google_jwks: GoogleJwksCache::new(),
    };

    (create_router(state), store, jwt, dir, user)
}

async fn json_body(res: axum::response::Response) -> serde_json::Value {
    let bytes = to_bytes(res.into_body(), usize::MAX)
        .await
        .expect("read body");
    serde_json::from_slice(&bytes).expect("valid json")
}

#[tokio::test]
async fn test_invalid_api_key_returns_firebase_error() {
    let (app, _, _, _dir, _) = setup_test_app().await;

    let req = Request::builder()
        .method("POST")
        .uri("/v1/accounts:lookup?key=wrong_key")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"idToken":"abc"}"#))
        .unwrap();

    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);

    let body = json_body(res).await;
    assert_eq!(body["error"]["code"], 400);
    assert_eq!(body["error"]["message"], "INVALID_API_KEY");
    assert_eq!(body["error"]["errors"][0]["domain"], "global");
    assert_eq!(body["error"]["errors"][0]["reason"], "invalid");
}

#[tokio::test]
async fn test_jwt_claims_and_dual_lookup_routes() {
    let (app, _, jwt, _dir, user) = setup_test_app().await;
    let id_token = jwt
        .issue_id_token("demo-project", &user, "password", 3600)
        .expect("issue id token");

    let claims = jwt.verify_id_token(&id_token).expect("verify id token");
    assert_eq!(claims.iss, "https://securetoken.google.com/demo-project");
    assert_eq!(claims.aud, "demo-project");
    assert_eq!(claims.sub, "uid_alice_001");
    assert_eq!(claims.user_id, "uid_alice_001");
    assert_eq!(claims.email.as_deref(), Some("alice@example.com"));
    assert_eq!(claims.email_verified, Some(true));
    assert_eq!(claims.firebase.sign_in_provider, "password");

    for path in [
        "/v1/accounts:lookup?key=fb_key_demo",
        "/identitytoolkit.googleapis.com/v1/accounts:lookup?key=fb_key_demo",
    ] {
        let req = Request::builder()
            .method("POST")
            .uri(path)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(format!(r#"{{"idToken":"{}"}}"#, id_token)))
            .unwrap();

        let res = app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = json_body(res).await;
        assert_eq!(body["kind"], "identitytoolkit#GetAccountInfoResponse");
        assert_eq!(body["users"][0]["localId"], "uid_alice_001");
        assert_eq!(body["users"][0]["email"], "alice@example.com");
        assert_eq!(body["users"][0]["emailVerified"], true);
    }

    // Multi-app isolation: demo-project token rejected on other-project key
    let cross_req = Request::builder()
        .method("POST")
        .uri("/v1/accounts:lookup?key=fb_key_other")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(format!(r#"{{"idToken":"{}"}}"#, id_token)))
        .unwrap();
    let cross_res = app.oneshot(cross_req).await.unwrap();
    assert_eq!(cross_res.status(), StatusCode::BAD_REQUEST);
    let cross_body = json_body(cross_res).await;
    assert_eq!(cross_body["error"]["message"], "INVALID_ID_TOKEN");
}

#[tokio::test]
async fn test_token_refresh_and_revocation() {
    let (app, store, _, _dir, user) = setup_test_app().await;

    let refresh_token = store
        .issue_refresh_token(&user.app_id, "demo-project", &user.uid, "password", 86400)
        .expect("issue refresh token");

    // 1. Form-urlencoded on /securetoken.googleapis.com/v1/token
    let form_req = Request::builder()
        .method("POST")
        .uri("/securetoken.googleapis.com/v1/token?key=fb_key_demo")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(Body::from(format!(
            "grant_type=refresh_token&refresh_token={}",
            refresh_token
        )))
        .unwrap();

    let form_res = app.clone().oneshot(form_req).await.unwrap();
    assert_eq!(form_res.status(), StatusCode::OK);
    let form_body = json_body(form_res).await;
    assert_eq!(form_body["token_type"], "Bearer");
    assert_eq!(form_body["user_id"], "uid_alice_001");
    assert_eq!(form_body["project_id"], "demo-project");
    assert_eq!(form_body["refresh_token"], refresh_token);
    assert!(form_body["id_token"].as_str().unwrap().contains('.'));

    // 2. JSON on /v1/token
    let json_req = Request::builder()
        .method("POST")
        .uri("/v1/token?key=fb_key_demo")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(format!(
            r#"{{"grant_type":"refresh_token","refresh_token":"{}"}}"#,
            refresh_token
        )))
        .unwrap();
    let json_res = app.clone().oneshot(json_req).await.unwrap();
    assert_eq!(json_res.status(), StatusCode::OK);

    // 3. Revoke token
    let revoke_req = Request::builder()
        .method("POST")
        .uri("/v1/accounts:revokeToken?key=fb_key_demo")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(format!(
            r#"{{"refreshToken":"{}"}}"#,
            refresh_token
        )))
        .unwrap();
    let revoke_res = app.clone().oneshot(revoke_req).await.unwrap();
    assert_eq!(revoke_res.status(), StatusCode::OK);
    let revoke_body = json_body(revoke_res).await;
    assert_eq!(revoke_body["kind"], "identitytoolkit#RevokeTokenResponse");

    // 4. Subsequent refresh must fail with INVALID_REFRESH_TOKEN
    let after_revoke_req = Request::builder()
        .method("POST")
        .uri("/v1/token?key=fb_key_demo")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(format!(
            r#"{{"grant_type":"refresh_token","refresh_token":"{}"}}"#,
            refresh_token
        )))
        .unwrap();
    let after_revoke_res = app.oneshot(after_revoke_req).await.unwrap();
    assert_eq!(after_revoke_res.status(), StatusCode::BAD_REQUEST);
    let err_body = json_body(after_revoke_res).await;
    assert_eq!(err_body["error"]["message"], "INVALID_REFRESH_TOKEN");
}
