use super::{extract_cookie, AppState};
use axum::{
    extract::State,
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub success: bool,
    pub username: String,
}

pub async fn admin_login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<LoginRequest>,
) -> Result<Response, (StatusCode, Json<serde_json::Value>)> {
    let ip = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "127.0.0.1".to_string());

    {
        let mut limiter = state.rate_limiter.lock().map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": "Internal synchronization error" })),
            )
        })?;

        if limiter.is_locked(&ip) {
            return Err((
                StatusCode::TOO_MANY_REQUESTS,
                Json(serde_json::json!({
                    "error": "Too many failed login attempts. Please wait 60 seconds."
                })),
            ));
        }
    }

    let auth_res = state
        .store
        .authenticate(&payload.username, &payload.password);
    match auth_res {
        Ok(Some(admin)) => {
            if let Ok(mut limiter) = state.rate_limiter.lock() {
                limiter.reset(&ip);
            }

            let user_agent = headers
                .get(header::USER_AGENT)
                .and_then(|v| v.to_str().ok());

            let token = state
                .store
                .create_session(
                    &admin.id,
                    Some(&ip),
                    user_agent,
                    state.config.session_ttl_secs,
                )
                .map_err(|e| {
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(serde_json::json!({ "error": e.to_string() })),
                    )
                })?;

            let secure_flag = if state.config.secure_cookie {
                "; Secure"
            } else {
                ""
            };
            let cookie_header = format!(
                "flamebaze_session={}; HttpOnly; SameSite=Lax; Path=/; Max-Age={}{}",
                token, state.config.session_ttl_secs, secure_flag
            );

            let header_val = HeaderValue::from_str(&cookie_header).map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({ "error": e.to_string() })),
                )
            })?;

            let body = Json(LoginResponse {
                success: true,
                username: admin.username,
            });

            let mut response = body.into_response();
            response
                .headers_mut()
                .insert(header::SET_COOKIE, header_val);
            Ok(response)
        }
        _ => {
            if let Ok(mut limiter) = state.rate_limiter.lock() {
                limiter.record_failure(&ip);
            }
            Err((
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({ "error": "Invalid username or password" })),
            ))
        }
    }
}

pub async fn admin_logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, (StatusCode, Json<serde_json::Value>)> {
    if let Some(cookie) = extract_cookie(&headers, "flamebaze_session") {
        let _ = state.store.delete_session(&cookie);
    }

    let secure_flag = if state.config.secure_cookie {
        "; Secure"
    } else {
        ""
    };
    let clear_cookie = format!(
        "flamebaze_session=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0{}",
        secure_flag
    );

    let header_val = HeaderValue::from_str(&clear_cookie).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "error": e.to_string() })),
        )
    })?;

    let mut response = Json(serde_json::json!({ "success": true })).into_response();
    response
        .headers_mut()
        .insert(header::SET_COOKIE, header_val);
    Ok(response)
}

#[derive(Serialize)]
pub struct MeResponse {
    pub id: String,
    pub username: String,
    pub role: String,
}

pub async fn admin_me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<MeResponse>, (StatusCode, Json<serde_json::Value>)> {
    let cookie = extract_cookie(&headers, "flamebaze_session").ok_or_else(|| {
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

    Ok(Json(MeResponse {
        id: admin.id,
        username: admin.username,
        role: admin.role,
    }))
}
