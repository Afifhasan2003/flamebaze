use crate::http::apps::require_admin;
use crate::http::AppState;
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::Deserialize;

type ApiError = (StatusCode, Json<serde_json::Value>);

fn internal_err(err: anyhow::Error) -> ApiError {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(serde_json::json!({ "error": err.to_string() })),
    )
}

fn bad_request(msg: impl Into<String>) -> ApiError {
    (
        StatusCode::BAD_REQUEST,
        Json(serde_json::json!({ "error": msg.into() })),
    )
}

fn not_found(msg: impl Into<String>) -> ApiError {
    (
        StatusCode::NOT_FOUND,
        Json(serde_json::json!({ "error": msg.into() })),
    )
}

pub async fn get_storage_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    require_admin(&state, &headers)?;
    let app = state
        .store
        .get_app(&id)
        .map_err(internal_err)?
        .ok_or_else(|| not_found("App not found"))?;
    let rules = state
        .store
        .get_storage_rules(&app.id)
        .map_err(internal_err)?;
    Ok(Json(rules))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateStorageRulesRequest {
    pub rules_text: String,
}

pub async fn update_storage_rules(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(payload): Json<UpdateStorageRulesRequest>,
) -> Result<impl IntoResponse, ApiError> {
    require_admin(&state, &headers)?;
    let app = state
        .store
        .get_app(&id)
        .map_err(internal_err)?
        .ok_or_else(|| not_found("App not found"))?;
    let trimmed = payload.rules_text.trim();
    if trimmed.is_empty() || !trimmed.contains("firebase.storage") {
        return Err(bad_request(
            "Rules must include a 'service firebase.storage' block.",
        ));
    }
    let rules = state
        .store
        .upsert_storage_rules(&app.id, &payload.rules_text)
        .map_err(internal_err)?;
    Ok(Json(rules))
}

pub async fn get_storage_usage(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    require_admin(&state, &headers)?;
    let app = state
        .store
        .get_app(&id)
        .map_err(internal_err)?
        .ok_or_else(|| not_found("App not found"))?;
    let usage = state
        .store
        .get_storage_usage(&state.config.data_dir, &app.project_id)
        .map_err(internal_err)?;
    Ok(Json(usage))
}
