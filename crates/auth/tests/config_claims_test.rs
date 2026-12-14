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

async fn setup_app() -> (axum::Router, AuthStore, JwtManager, tempfile::TempDir) {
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
        jwt: jwt.clone(),
        google_jwks: GoogleJwksCache::new(),
    };

    (create_router(state), store, jwt, dir)
}

async fn read_json(res: axum::response::Response) -> serde_json::Value {
    let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn test_project_config_endpoint() {
    let (app, store, _, _dir) = setup_app().await;

    store
        .set_google_oauth_config("1:100:web:abc", true, "cid-123", "csec-456")
        .unwrap();
    store
        .set_phone_auth_config("1:100:web:abc", true, false)
        .unwrap();
    store
        .set_authorized_domains(
            "1:100:web:abc",
            &["localhost".to_string(), "app.example.com".to_string()],
        )
        .unwrap();

    // Valid projectId + key
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/identitytoolkit.googleapis.com/v1/projects/demo-project/config?key=fb_key_demo")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = read_json(res).await;
    assert_eq!(body["name"], "projects/demo-project/config");
    assert_eq!(body["signIn"]["google"]["enabled"], true);
    assert_eq!(body["signIn"]["phoneNumber"]["enabled"], true);
    assert_eq!(
        body["authorizedDomains"],
        serde_json::json!(["app.example.com", "localhost"])
    );

    // Mismatched projectId -> 404 PROJECT_NOT_FOUND
    let mismatch = app
        .oneshot(
            Request::builder()
                .uri("/v1/projects/other-project/config?key=fb_key_demo")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(mismatch.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_provider_unlinking_and_custom_claims_in_jwt() {
    let (app, store, jwt, _dir) = setup_app().await;

    let mut claims_map = serde_json::Map::new();
    claims_map.insert("role".to_string(), serde_json::json!("moderator"));
    claims_map.insert("tier".to_string(), serde_json::json!(2));

    let user = AuthUser {
        uid: "uid_claims_1".to_string(),
        app_id: "1:100:web:abc".to_string(),
        email: Some("mod@example.com".to_string()),
        email_verified: true,
        phone_number: Some("+15550101".to_string()),
        display_name: Some("Mod".to_string()),
        photo_url: None,
        providers: vec![
            "password".to_string(),
            "google.com".to_string(),
            "phone".to_string(),
        ],
        disabled: false,
        valid_since: "1700000000".to_string(),
        created_at: "1700000000".to_string(),
        last_login_at: None,
        custom_claims: claims_map,
    };
    store.upsert_user(&user).unwrap();

    // Issue JWT and verify custom claims are embedded
    let id_token = jwt
        .issue_id_token("demo-project", &user, "password", 3600)
        .unwrap();
    let decoded = jwt.verify_id_token(&id_token).unwrap();
    assert_eq!(
        decoded.custom_claims.get("role"),
        Some(&serde_json::json!("moderator"))
    );
    assert_eq!(
        decoded.custom_claims.get("tier"),
        Some(&serde_json::json!(2))
    );

    // Unlink google.com and phone via accounts:update deleteProvider
    let res = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/accounts:update?key=fb_key_demo")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "idToken": id_token,
                        "deleteProvider": ["google.com", "phone"],
                        "returnSecureToken": true
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = read_json(res).await;
    let providers = body["providerUserInfo"].as_array().unwrap();
    assert_eq!(providers.len(), 1);
    assert_eq!(providers[0]["providerId"], "password");

    // Verify updated custom claims via store
    assert!(store
        .set_user_custom_claims(
            "1:100:web:abc",
            "uid_claims_1",
            serde_json::Map::from_iter([("admin".to_string(), serde_json::json!(true))]),
        )
        .unwrap());
    let reloaded = store
        .get_user("1:100:web:abc", "uid_claims_1")
        .unwrap()
        .unwrap();
    assert_eq!(
        reloaded.custom_claims.get("admin"),
        Some(&serde_json::json!(true))
    );
}
