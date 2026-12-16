use crate::admin_store::UpdateStorageSettingsInput;
use crate::http::apps::require_admin;
use crate::http::AppState;
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use reqwest::header::{HeaderMap as ReqHeaders, HeaderValue, HOST};
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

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

pub async fn get_storage_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ApiError> {
    require_admin(&state, &headers)?;
    let cfg = state.store.get_storage_settings().map_err(internal_err)?;
    Ok(Json(cfg))
}

pub async fn update_storage_settings(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<UpdateStorageSettingsInput>,
) -> Result<impl IntoResponse, ApiError> {
    require_admin(&state, &headers)?;
    let provider = payload.provider.trim().to_ascii_lowercase();
    if !matches!(provider.as_str(), "local" | "s3" | "r2") {
        return Err(bad_request("Provider must be 'local', 's3', or 'r2'"));
    }
    if payload.max_storage_bytes == 0 || payload.max_file_size_bytes == 0 {
        return Err(bad_request("Storage limits must be greater than 0"));
    }
    if provider != "local" {
        if payload.backing_bucket.trim().is_empty() {
            return Err(bad_request("Backing bucket is required for S3/R2"));
        }
        if payload.access_key_id.trim().is_empty() {
            return Err(bad_request("Access Key ID is required for S3/R2"));
        }
        if provider == "r2" && payload.endpoint_url.trim().is_empty() {
            return Err(bad_request("Endpoint URL is required for Cloudflare R2"));
        }
    }

    let updated = state
        .store
        .upsert_storage_settings(payload)
        .map_err(|e| bad_request(e.to_string()))?;
    Ok(Json(updated))
}

pub async fn test_storage_connection(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<UpdateStorageSettingsInput>,
) -> Result<impl IntoResponse, ApiError> {
    require_admin(&state, &headers)?;
    let provider = payload.provider.trim().to_ascii_lowercase();
    if provider == "local" {
        return Ok(Json(serde_json::json!({
            "ok": true,
            "message": "Local filesystem storage is ready."
        })));
    }

    let existing = state.store.get_storage_settings().map_err(internal_err)?;
    let secret = match payload.secret_access_key.as_deref().map(str::trim) {
        Some(s) if !s.is_empty() => s.to_string(),
        _ => existing.secret_access_key,
    };

    let bucket = payload.backing_bucket.trim();
    let access_key = payload.access_key_id.trim();
    if bucket.is_empty() || access_key.is_empty() || secret.is_empty() {
        return Ok(Json(serde_json::json!({
            "ok": false,
            "message": "Backing bucket, Access Key ID, and Secret Access Key are required."
        })));
    }

    let region = if payload.region.trim().is_empty() {
        if provider == "r2" {
            "auto".to_string()
        } else {
            "us-east-1".to_string()
        }
    } else {
        payload.region.trim().to_string()
    };

    let endpoint = if !payload.endpoint_url.trim().is_empty() {
        payload
            .endpoint_url
            .trim()
            .trim_end_matches('/')
            .to_string()
    } else if provider == "s3" {
        format!("https://s3.{region}.amazonaws.com")
    } else {
        return Ok(Json(serde_json::json!({
            "ok": false,
            "message": "Endpoint URL is required for Cloudflare R2."
        })));
    };

    let Some(host) = endpoint
        .strip_prefix("https://")
        .or_else(|| endpoint.strip_prefix("http://"))
        .and_then(|s| s.split('/').next())
    else {
        return Ok(Json(serde_json::json!({
            "ok": false,
            "message": "Endpoint URL must start with http:// or https://"
        })));
    };

    let (amz_date, date_stamp) = utc_timestamps();
    let payload_hash = sha256_hex(b"");
    let canonical_uri = format!("/{bucket}");
    let canonical_headers =
        format!("host:{host}\nx-amz-content-sha256:{payload_hash}\nx-amz-date:{amz_date}\n");
    let signed_headers = "host;x-amz-content-sha256;x-amz-date";
    let canonical_request =
        format!("HEAD\n{canonical_uri}\n\n{canonical_headers}\n{signed_headers}\n{payload_hash}");
    let scope = format!("{date_stamp}/{region}/s3/aws4_request");
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{}",
        sha256_hex(canonical_request.as_bytes())
    );

    let k_date = hmac_sha256(format!("AWS4{secret}").as_bytes(), date_stamp.as_bytes());
    let k_region = hmac_sha256(&k_date, region.as_bytes());
    let k_service = hmac_sha256(&k_region, b"s3");
    let k_signing = hmac_sha256(&k_service, b"aws4_request");
    let sig = hex::encode(hmac_sha256(&k_signing, string_to_sign.as_bytes()));
    let auth_hdr = format!(
        "AWS4-HMAC-SHA256 Credential={access_key}/{scope}, SignedHeaders={signed_headers}, Signature={sig}"
    );

    let mut req_headers = ReqHeaders::new();
    if let Ok(v) = HeaderValue::from_str(host) {
        req_headers.insert(HOST, v);
    }
    if let Ok(v) = HeaderValue::from_str(&amz_date) {
        req_headers.insert("x-amz-date", v);
    }
    if let Ok(v) = HeaderValue::from_str(&payload_hash) {
        req_headers.insert("x-amz-content-sha256", v);
    }
    if let Ok(v) = HeaderValue::from_str(&auth_hdr) {
        req_headers.insert("authorization", v);
    }

    let client = match reqwest::Client::builder().build() {
        Ok(c) => c,
        Err(e) => {
            return Ok(Json(serde_json::json!({
                "ok": false,
                "message": format!("HTTP client error: {e}")
            })));
        }
    };

    let url = format!("{endpoint}{canonical_uri}");
    match client.head(&url).headers(req_headers).send().await {
        Ok(resp) if resp.status().is_success() => Ok(Json(serde_json::json!({
            "ok": true,
            "message": format!("Connected to bucket '{bucket}' (HTTP {}).", resp.status().as_u16())
        }))),
        Ok(resp) => Ok(Json(serde_json::json!({
            "ok": false,
            "message": format!("Connection failed with HTTP {}. Check credentials and bucket name.", resp.status().as_u16())
        }))),
        Err(e) => Ok(Json(serde_json::json!({
            "ok": false,
            "message": format!("Connection error: {e}")
        }))),
    }
}

fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    hex::encode(h.finalize())
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    const BLOCK: usize = 64;
    let mut k = [0u8; BLOCK];
    if key.len() > BLOCK {
        k[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let mut o_pad = [0x5cu8; BLOCK];
    let mut i_pad = [0x36u8; BLOCK];
    for i in 0..BLOCK {
        o_pad[i] ^= k[i];
        i_pad[i] ^= k[i];
    }
    let mut inner = Sha256::new();
    inner.update(i_pad);
    inner.update(data);
    let inner_hash = inner.finalize();
    let mut outer = Sha256::new();
    outer.update(o_pad);
    outer.update(inner_hash);
    outer.finalize().into()
}

fn utc_timestamps() -> (String, String) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let days = (secs / 86400) as i64;
    let tod = secs % 86400;
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let year = y + if m <= 2 { 1 } else { 0 };
    let date_stamp = format!("{:04}{:02}{:02}", year, m, d);
    let amz_date = format!(
        "{}T{:02}{:02}{:02}Z",
        date_stamp,
        tod / 3600,
        (tod % 3600) / 60,
        tod % 60
    );
    (amz_date, date_stamp)
}
