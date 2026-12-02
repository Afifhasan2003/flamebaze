use crate::error::FirebaseError;
use crate::store::{AuthApp, AuthUser};
use crate::AuthState;
use axum::{
    body::Bytes,
    extract::{Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};

const ID_TOKEN_TTL_SECS: u64 = 3600;

#[derive(Debug, Deserialize)]
pub struct ApiKeyQuery {
    pub key: Option<String>,
}

fn resolve_app_from_query(
    state: &AuthState,
    query: &ApiKeyQuery,
) -> Result<AuthApp, FirebaseError> {
    let key = query
        .key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(FirebaseError::invalid_api_key)?;

    state
        .store
        .resolve_app_by_api_key(key)
        .map_err(|e| FirebaseError::internal(e.to_string()))?
        .ok_or_else(FirebaseError::invalid_api_key)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LookupRequest {
    pub id_token: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderUserInfo {
    pub provider_id: String,
    pub federated_id: Option<String>,
    pub email: Option<String>,
    pub raw_id: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LookupUserRecord {
    pub local_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    pub email_verified: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_url: Option<String>,
    pub provider_user_info: Vec<ProviderUserInfo>,
    pub valid_since: String,
    pub disabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_login_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
pub struct LookupResponse {
    pub kind: &'static str,
    pub users: Vec<LookupUserRecord>,
}

fn to_lookup_user(user: AuthUser) -> LookupUserRecord {
    let provider_user_info = user
        .providers
        .iter()
        .map(|prov| ProviderUserInfo {
            provider_id: prov.clone(),
            federated_id: user.email.clone().or_else(|| user.phone_number.clone()),
            email: user.email.clone(),
            raw_id: user.email.clone().or_else(|| user.phone_number.clone()),
        })
        .collect();

    LookupUserRecord {
        local_id: user.uid,
        email: user.email,
        email_verified: user.email_verified,
        phone_number: user.phone_number,
        display_name: user.display_name,
        photo_url: user.photo_url,
        provider_user_info,
        valid_since: user.valid_since,
        disabled: user.disabled,
        last_login_at: user.last_login_at,
        created_at: user.created_at,
    }
}

pub async fn accounts_lookup(
    State(state): State<AuthState>,
    Query(query): Query<ApiKeyQuery>,
    Json(payload): Json<LookupRequest>,
) -> Result<Json<LookupResponse>, FirebaseError> {
    let app = resolve_app_from_query(&state, &query)?;
    let id_token = payload
        .id_token
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(FirebaseError::invalid_id_token)?;

    let claims = state.jwt.verify_id_token(id_token)?;
    if claims.aud != app.project_id {
        return Err(FirebaseError::invalid_id_token());
    }

    let user = state
        .store
        .get_user(&app.app_id, &claims.sub)
        .map_err(|e| FirebaseError::internal(e.to_string()))?
        .ok_or_else(FirebaseError::user_not_found)?;

    Ok(Json(LookupResponse {
        kind: "identitytoolkit#GetAccountInfoResponse",
        users: vec![to_lookup_user(user)],
    }))
}

#[derive(Debug, Deserialize)]
pub struct TokenRequest {
    pub grant_type: Option<String>,
    pub refresh_token: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub expires_in: String,
    pub token_type: &'static str,
    pub refresh_token: String,
    pub id_token: String,
    pub user_id: String,
    pub project_id: String,
}

fn parse_token_request(headers: &HeaderMap, body: &Bytes) -> Result<TokenRequest, FirebaseError> {
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    let trimmed = std::str::from_utf8(body)
        .map_err(|_| FirebaseError::bad_request("INVALID_REQUEST"))?
        .trim();

    if content_type.contains("application/x-www-form-urlencoded") || !trimmed.starts_with('{') {
        let mut grant_type = None;
        let mut refresh_token = None;
        for pair in trimmed.split('&') {
            if let Some((k, v)) = pair.split_once('=') {
                let key = percent_decode(k);
                let val = percent_decode(v);
                match key.as_str() {
                    "grant_type" => grant_type = Some(val),
                    "refresh_token" => refresh_token = Some(val),
                    _ => {}
                }
            }
        }
        return Ok(TokenRequest {
            grant_type,
            refresh_token,
        });
    }

    serde_json::from_slice(body).map_err(|_| FirebaseError::bad_request("INVALID_JSON"))
}

fn percent_decode(input: &str) -> String {
    let mut out = Vec::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                    out.push((h << 4) | l);
                    i += 3;
                } else {
                    out.push(b'%');
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub async fn exchange_token(
    State(state): State<AuthState>,
    Query(query): Query<ApiKeyQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<TokenResponse>, FirebaseError> {
    let app = resolve_app_from_query(&state, &query)?;
    let req = parse_token_request(&headers, &body)?;

    match req.grant_type.as_deref() {
        Some("refresh_token") => {}
        _ => return Err(FirebaseError::invalid_grant_type()),
    }

    let refresh_token = req
        .refresh_token
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(FirebaseError::missing_refresh_token)?;

    let token_record = state
        .store
        .verify_refresh_token(refresh_token)
        .map_err(|e| FirebaseError::internal(e.to_string()))?
        .ok_or_else(FirebaseError::invalid_refresh_token)?;

    if token_record.app_id != app.app_id {
        return Err(FirebaseError::invalid_refresh_token());
    }

    let user = state
        .store
        .get_user(&app.app_id, &token_record.uid)
        .map_err(|e| FirebaseError::internal(e.to_string()))?
        .ok_or_else(FirebaseError::user_not_found)?;

    if user.disabled {
        return Err(FirebaseError::user_disabled());
    }

    let id_token = state
        .jwt
        .issue_id_token(
            &app.project_id,
            &user,
            &token_record.sign_in_provider,
            ID_TOKEN_TTL_SECS,
        )
        .map_err(|e| FirebaseError::internal(e.to_string()))?;

    Ok(Json(TokenResponse {
        access_token: id_token.clone(),
        expires_in: ID_TOKEN_TTL_SECS.to_string(),
        token_type: "Bearer",
        refresh_token: refresh_token.to_string(),
        id_token,
        user_id: user.uid,
        project_id: app.project_id,
    }))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RevokeTokenRequest {
    pub refresh_token: Option<String>,
    pub id_token: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct RevokeTokenResponse {
    pub kind: &'static str,
}

pub async fn revoke_token(
    State(state): State<AuthState>,
    Query(query): Query<ApiKeyQuery>,
    Json(payload): Json<RevokeTokenRequest>,
) -> Result<Json<RevokeTokenResponse>, FirebaseError> {
    let app = resolve_app_from_query(&state, &query)?;

    let mut revoked_any = false;

    if let Some(rt) = payload
        .refresh_token
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        state
            .store
            .revoke_refresh_token(&app.app_id, rt)
            .map_err(|e| FirebaseError::internal(e.to_string()))?;
        revoked_any = true;
    }

    if let Some(id_tok) = payload
        .id_token
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let claims = state.jwt.verify_id_token(id_tok)?;
        if claims.aud != app.project_id {
            return Err(FirebaseError::invalid_id_token());
        }
        state
            .store
            .revoke_user_refresh_tokens(&app.app_id, &claims.sub)
            .map_err(|e| FirebaseError::internal(e.to_string()))?;
        revoked_any = true;
    }

    if !revoked_any {
        return Err(FirebaseError::missing_refresh_token());
    }

    Ok(Json(RevokeTokenResponse {
        kind: "identitytoolkit#RevokeTokenResponse",
    }))
}

pub async fn v1_dispatch(
    State(state): State<AuthState>,
    Path(action): Path<String>,
    Query(query): Query<ApiKeyQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, FirebaseError> {
    match action.as_str() {
        "accounts:lookup" => {
            let payload: LookupRequest = serde_json::from_slice(&body)
                .map_err(|_| FirebaseError::bad_request("INVALID_JSON"))?;
            Ok(accounts_lookup(State(state), Query(query), Json(payload))
                .await?
                .into_response())
        }
        "accounts:revokeToken" => {
            let payload: RevokeTokenRequest = serde_json::from_slice(&body)
                .map_err(|_| FirebaseError::bad_request("INVALID_JSON"))?;
            Ok(revoke_token(State(state), Query(query), Json(payload))
                .await?
                .into_response())
        }
        "token" => Ok(exchange_token(State(state), Query(query), headers, body)
            .await?
            .into_response()),
        _ => Err(FirebaseError::new(
            StatusCode::NOT_FOUND,
            "NOT_FOUND",
            "notFound",
        )),
    }
}
