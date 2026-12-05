use crate::admin_store::AppRecord;
use crate::config::AdminMode;
use crate::http::{extract_cookie, AppState};
use axum::{
    extract::{Path, State},
    http::{header, HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};

pub(crate) fn require_admin(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<(), (StatusCode, Json<serde_json::Value>)> {
    if state.config.admin_mode == AdminMode::None {
        return Ok(());
    }

    let cookie = extract_cookie(headers, "flamebaze_session").ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "Not authenticated" })),
        )
    })?;

    let admin = state
        .store
        .verify_session(&cookie)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({ "error": "Session invalid or expired" })),
            )
        })?;

    if admin.disabled {
        return Err((
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({ "error": "Administrator account is disabled" })),
        ));
    }

    Ok(())
}

#[derive(Serialize)]
pub struct AppsListResponse {
    pub apps: Vec<AppRecord>,
}

pub async fn list_apps(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<AppsListResponse>, (StatusCode, Json<serde_json::Value>)> {
    require_admin(&state, &headers)?;
    let apps = state.store.list_apps().map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
    })?;
    Ok(Json(AppsListResponse { apps }))
}

#[derive(Deserialize)]
pub struct CreateAppRequest {
    pub name: String,
    pub project_id: Option<String>,
}

pub async fn create_app(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<CreateAppRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    require_admin(&state, &headers)?;
    let name = payload.name.trim();
    if name.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "App name is required" })),
        ));
    }

    let app = state
        .store
        .create_app(name, payload.project_id.as_deref())
        .map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
        })?;

    Ok((StatusCode::CREATED, Json(app)))
}

pub async fn get_app(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<AppRecord>, (StatusCode, Json<serde_json::Value>)> {
    require_admin(&state, &headers)?;
    let app = state
        .store
        .get_app(&id)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": "App not found" })),
            )
        })?;

    Ok(Json(app))
}

pub async fn get_app_secrets(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    require_admin(&state, &headers)?;
    let app = state
        .store
        .get_app(&id)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e.to_string() })),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": "App not found" })),
            )
        })?;

    let host = headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .map(|h| h.split(':').next().unwrap_or("localhost"))
        .unwrap_or("localhost");

    let secrets = serde_json::json!({
        "apiKey": app.api_key,
        "authDomain": format!("{}:9099", host),
        "projectId": app.project_id,
        "storageBucket": format!("{}.appspot.com", app.project_id),
        "appId": app.id,
        "flamebaze": {
            "appName": app.name,
            "consoleUrl": format!("http://{}:{}", host, state.config.port),
            "authUrl": format!("http://{}:9099", host),
            "flamestoreUrl": format!("http://{}:8080", host),
            "storageUrl": format!("http://{}:9199", host),
            "functionsUrl": format!("http://{}:5001", host)
        }
    });

    Ok((
        [(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{}-secrets.json\"", app.project_id),
        )],
        Json(secrets),
    ))
}
