use axum::{
    body::Bytes,
    extract::{Path as AxumPath, State},
    http::{header, HeaderMap, StatusCode},
    response::IntoResponse,
    routing::put,
    Router,
};
use flamebaze_storage::backend::StorageBackend;
use flamebaze_storage::{S3Backend, StorageConfig};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, Default)]
struct MockS3State {
    objects: Arc<Mutex<HashMap<String, Vec<u8>>>>,
    last_auth: Arc<Mutex<Option<String>>>,
}

async fn mock_head_bucket(
    State(state): State<MockS3State>,
    headers: HeaderMap,
    AxumPath(_bucket): AxumPath<String>,
) -> impl IntoResponse {
    if let Some(auth) = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    {
        *state.last_auth.lock().unwrap() = Some(auth.to_string());
    }
    StatusCode::OK
}

async fn mock_put_object(
    State(state): State<MockS3State>,
    headers: HeaderMap,
    AxumPath((bucket, key)): AxumPath<(String, String)>,
    body: Bytes,
) -> impl IntoResponse {
    if let Some(auth) = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    {
        *state.last_auth.lock().unwrap() = Some(auth.to_string());
    }
    state
        .objects
        .lock()
        .unwrap()
        .insert(format!("{bucket}/{key}"), body.to_vec());
    StatusCode::OK
}

async fn mock_get_object(
    State(state): State<MockS3State>,
    headers: HeaderMap,
    AxumPath((bucket, key)): AxumPath<(String, String)>,
) -> impl IntoResponse {
    let full = format!("{bucket}/{key}");
    let guard = state.objects.lock().unwrap();
    let Some(data) = guard.get(&full) else {
        return (StatusCode::NOT_FOUND, Vec::new()).into_response();
    };
    if let Some(range) = headers.get(header::RANGE).and_then(|v| v.to_str().ok()) {
        if let Some(spec) = range.strip_prefix("bytes=") {
            if let Some((s, e)) = spec.split_once('-') {
                let start: usize = s.parse().unwrap_or(0);
                let end: usize = e.parse().unwrap_or(data.len().saturating_sub(1));
                let slice = &data[start..=end.min(data.len().saturating_sub(1))];
                return (StatusCode::PARTIAL_CONTENT, slice.to_vec()).into_response();
            }
        }
    }
    (StatusCode::OK, data.clone()).into_response()
}

async fn mock_delete_object(
    State(state): State<MockS3State>,
    AxumPath((bucket, key)): AxumPath<(String, String)>,
) -> impl IntoResponse {
    state
        .objects
        .lock()
        .unwrap()
        .remove(&format!("{bucket}/{key}"));
    StatusCode::NO_CONTENT
}

#[test]
fn test_s3_prefix_mapping_and_config_validation() {
    assert_eq!(
        S3Backend::prefixed_key("myproj.appspot.com", "avatars/user.png").unwrap(),
        "myproj.appspot.com/avatars/user.png"
    );
    assert!(S3Backend::prefixed_key("myproj.appspot.com", "../secret").is_err());

    // Missing R2 endpoint_url rejected
    let bad_r2 = StorageConfig {
        provider: "r2".to_string(),
        backing_bucket: Some("b".to_string()),
        access_key_id: Some("ak".to_string()),
        secret_access_key: Some("sk".to_string()),
        ..StorageConfig::default()
    };
    assert!(S3Backend::from_config(&bad_r2).is_err());

    // Valid R2 config succeeds
    let good_r2 = StorageConfig {
        provider: "r2".to_string(),
        endpoint_url: Some("https://acct123.r2.cloudflarestorage.com".to_string()),
        backing_bucket: Some("flamebaze-objects".to_string()),
        access_key_id: Some("ak".to_string()),
        secret_access_key: Some("sk".to_string()),
        ..StorageConfig::default()
    };
    assert!(S3Backend::from_config(&good_r2).is_ok());
}

#[tokio::test]
async fn test_s3_backend_crud_and_range_against_mock_server() {
    let state = MockS3State::default();
    let app = Router::new()
        .route("/:bucket", axum::routing::head(mock_head_bucket))
        .route(
            "/:bucket/*key",
            put(mock_put_object)
                .get(mock_get_object)
                .delete(mock_delete_object),
        )
        .with_state(state.clone());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    let backend = S3Backend::new(
        format!("http://{addr}"),
        "auto",
        "backing-bucket",
        "AKIA_TEST",
        "SECRET_TEST",
    )
    .unwrap();

    backend.test_connection().await.unwrap();
    let auth = state.last_auth.lock().unwrap().clone().unwrap();
    assert!(auth.starts_with("AWS4-HMAC-SHA256 Credential=AKIA_TEST/"));

    backend
        .put_object("demo.appspot.com", "docs/hello.txt", b"hello world!")
        .await
        .unwrap();

    let full = backend
        .get_object("demo.appspot.com", "docs/hello.txt")
        .await
        .unwrap();
    assert_eq!(full, b"hello world!");

    let slice = backend
        .get_range("demo.appspot.com", "docs/hello.txt", 6, 10)
        .await
        .unwrap();
    assert_eq!(slice, b"world");

    backend
        .delete_object("demo.appspot.com", "docs/hello.txt")
        .await
        .unwrap();
    assert!(backend
        .get_object("demo.appspot.com", "docs/hello.txt")
        .await
        .is_err());
}
