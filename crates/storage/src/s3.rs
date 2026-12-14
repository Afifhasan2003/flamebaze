use crate::backend::{validate_object_key, validate_segment, StorageBackend};
use crate::config::StorageConfig;
use crate::error::StorageError;
use async_trait::async_trait;
use reqwest::header::{HeaderMap, HeaderValue, HOST, RANGE};
use reqwest::{Client, Method, StatusCode};
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

/// S3-compatible object storage backend supporting AWS S3 and Cloudflare R2.
#[derive(Clone, Debug)]
pub struct S3Backend {
    client: Client,
    endpoint_url: String,
    region: String,
    backing_bucket: String,
    access_key_id: String,
    secret_access_key: String,
}

impl S3Backend {
    pub fn new(
        endpoint_url: impl Into<String>,
        region: impl Into<String>,
        backing_bucket: impl Into<String>,
        access_key_id: impl Into<String>,
        secret_access_key: impl Into<String>,
    ) -> Result<Self, StorageError> {
        let endpoint_url = endpoint_url.into().trim().trim_end_matches('/').to_string();
        let region = region.into().trim().to_string();
        let backing_bucket = backing_bucket.into().trim().to_string();
        let access_key_id = access_key_id.into().trim().to_string();
        let secret_access_key = secret_access_key.into().trim().to_string();

        if endpoint_url.is_empty()
            || (!endpoint_url.starts_with("http://") && !endpoint_url.starts_with("https://"))
        {
            return Err(StorageError::BadRequest(
                "Invalid S3/R2 endpoint_url".to_string(),
            ));
        }
        validate_segment(&backing_bucket, "backing_bucket")?;
        if access_key_id.is_empty() || secret_access_key.is_empty() {
            return Err(StorageError::BadRequest(
                "S3/R2 access_key_id and secret_access_key are required".to_string(),
            ));
        }

        let client = Client::builder()
            .build()
            .map_err(|e| StorageError::Internal(format!("HTTP client init failed: {e}")))?;

        Ok(Self {
            client,
            endpoint_url,
            region: if region.is_empty() {
                "us-east-1".to_string()
            } else {
                region
            },
            backing_bucket,
            access_key_id,
            secret_access_key,
        })
    }

    pub fn from_config(cfg: &StorageConfig) -> Result<Self, StorageError> {
        let provider = cfg.provider.trim().to_ascii_lowercase();
        let region =
            if provider == "r2" && (cfg.region.trim().is_empty() || cfg.region == "us-east-1") {
                "auto".to_string()
            } else {
                cfg.region.clone()
            };

        let endpoint_url = match cfg
            .endpoint_url
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(ep) => ep.to_string(),
            None if provider == "s3" => format!("https://s3.{}.amazonaws.com", region),
            None => {
                return Err(StorageError::BadRequest(
                    "endpoint_url is required for Cloudflare R2".to_string(),
                ));
            }
        };

        let backing_bucket = cfg
            .backing_bucket
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| StorageError::BadRequest("backing_bucket is required".to_string()))?;
        let access_key_id = cfg
            .access_key_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| StorageError::BadRequest("access_key_id is required".to_string()))?;
        let secret_access_key = cfg
            .secret_access_key
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| StorageError::BadRequest("secret_access_key is required".to_string()))?;

        Self::new(
            endpoint_url,
            region,
            backing_bucket,
            access_key_id,
            secret_access_key,
        )
    }

    /// Maps `(firebase_bucket, object_key)` to `<firebase_bucket>/<object_key>` inside `backing_bucket`.
    pub fn prefixed_key(bucket: &str, key: &str) -> Result<String, StorageError> {
        validate_segment(bucket, "bucket")?;
        let rel = validate_object_key(key)?;
        let normalized = rel
            .components()
            .filter_map(|c| c.as_os_str().to_str())
            .collect::<Vec<_>>()
            .join("/");
        let suffix = if key.ends_with('/') { "/" } else { "" };
        Ok(format!("{bucket}/{normalized}{suffix}"))
    }

    fn canonical_uri_for_key(&self, prefixed_key: &str) -> String {
        let encoded_key = prefixed_key
            .split('/')
            .map(aws_uri_encode)
            .collect::<Vec<_>>()
            .join("/");
        format!("/{}/{}", aws_uri_encode(&self.backing_bucket), encoded_key)
    }

    fn host_header(&self) -> Result<String, StorageError> {
        let stripped = self
            .endpoint_url
            .strip_prefix("https://")
            .or_else(|| self.endpoint_url.strip_prefix("http://"))
            .ok_or_else(|| StorageError::BadRequest("Invalid endpoint URL".to_string()))?;
        Ok(stripped.split('/').next().unwrap_or(stripped).to_string())
    }

    async fn send_signed(
        &self,
        method: Method,
        canonical_uri: &str,
        body: Vec<u8>,
        extra_headers: HeaderMap,
    ) -> Result<reqwest::Response, StorageError> {
        let host = self.host_header()?;
        let (amz_date, date_stamp) = utc_timestamps();
        let payload_hash = sha256_hex(&body);

        let mut headers = extra_headers;
        headers.insert(
            HOST,
            HeaderValue::from_str(&host)
                .map_err(|e| StorageError::Internal(format!("Invalid host header: {e}")))?,
        );
        headers.insert(
            "x-amz-date",
            HeaderValue::from_str(&amz_date)
                .map_err(|e| StorageError::Internal(format!("Invalid date header: {e}")))?,
        );
        headers.insert(
            "x-amz-content-sha256",
            HeaderValue::from_str(&payload_hash)
                .map_err(|e| StorageError::Internal(format!("Invalid hash header: {e}")))?,
        );

        let canonical_headers = format!(
            "host:{}\nx-amz-content-sha256:{}\nx-amz-date:{}\n",
            host, payload_hash, amz_date
        );
        let signed_headers = "host;x-amz-content-sha256;x-amz-date";
        let canonical_request = format!(
            "{}\n{}\n\n{}\n{}\n{}",
            method.as_str(),
            canonical_uri,
            canonical_headers,
            signed_headers,
            payload_hash
        );

        let scope = format!("{}/{}/s3/aws4_request", date_stamp, self.region);
        let string_to_sign = format!(
            "AWS4-HMAC-SHA256\n{}\n{}\n{}",
            amz_date,
            scope,
            sha256_hex(canonical_request.as_bytes())
        );

        let k_date = hmac_sha256(
            format!("AWS4{}", self.secret_access_key).as_bytes(),
            date_stamp.as_bytes(),
        );
        let k_region = hmac_sha256(&k_date, self.region.as_bytes());
        let k_service = hmac_sha256(&k_region, b"s3");
        let k_signing = hmac_sha256(&k_service, b"aws4_request");
        let signature = hex::encode(hmac_sha256(&k_signing, string_to_sign.as_bytes()));

        let auth_header = format!(
            "AWS4-HMAC-SHA256 Credential={}/{}, SignedHeaders={}, Signature={}",
            self.access_key_id, scope, signed_headers, signature
        );
        headers.insert(
            "authorization",
            HeaderValue::from_str(&auth_header)
                .map_err(|e| StorageError::Internal(format!("Invalid auth header: {e}")))?,
        );

        let url = format!("{}{}", self.endpoint_url, canonical_uri);
        self.client
            .request(method, url)
            .headers(headers)
            .body(body)
            .send()
            .await
            .map_err(|e| StorageError::Internal(format!("S3/R2 request failed: {e}")))
    }

    pub async fn test_connection(&self) -> Result<(), StorageError> {
        let canonical_uri = format!("/{}", aws_uri_encode(&self.backing_bucket));
        let resp = self
            .send_signed(Method::HEAD, &canonical_uri, Vec::new(), HeaderMap::new())
            .await?;
        if resp.status().is_success() {
            Ok(())
        } else {
            Err(StorageError::Internal(format!(
                "S3/R2 bucket check failed with HTTP {}",
                resp.status()
            )))
        }
    }
}

#[async_trait]
impl StorageBackend for S3Backend {
    async fn put_object(&self, bucket: &str, key: &str, data: &[u8]) -> Result<(), StorageError> {
        let prefixed = Self::prefixed_key(bucket, key)?;
        let uri = self.canonical_uri_for_key(&prefixed);
        let resp = self
            .send_signed(Method::PUT, &uri, data.to_vec(), HeaderMap::new())
            .await?;
        if resp.status().is_success() {
            Ok(())
        } else {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            Err(StorageError::Internal(format!(
                "S3/R2 PUT failed ({status}): {text}"
            )))
        }
    }

    async fn get_object(&self, bucket: &str, key: &str) -> Result<Vec<u8>, StorageError> {
        let prefixed = Self::prefixed_key(bucket, key)?;
        let uri = self.canonical_uri_for_key(&prefixed);
        let resp = self
            .send_signed(Method::GET, &uri, Vec::new(), HeaderMap::new())
            .await?;
        map_get_response(resp, key).await
    }

    async fn get_range(
        &self,
        bucket: &str,
        key: &str,
        start: u64,
        end_inclusive: u64,
    ) -> Result<Vec<u8>, StorageError> {
        if end_inclusive < start {
            return Ok(Vec::new());
        }
        let prefixed = Self::prefixed_key(bucket, key)?;
        let uri = self.canonical_uri_for_key(&prefixed);
        let mut headers = HeaderMap::new();
        headers.insert(
            RANGE,
            HeaderValue::from_str(&format!("bytes={start}-{end_inclusive}"))
                .map_err(|e| StorageError::Internal(e.to_string()))?,
        );
        let resp = self
            .send_signed(Method::GET, &uri, Vec::new(), headers)
            .await?;
        map_get_response(resp, key).await
    }

    async fn delete_object(&self, bucket: &str, key: &str) -> Result<(), StorageError> {
        let prefixed = Self::prefixed_key(bucket, key)?;
        let uri = self.canonical_uri_for_key(&prefixed);
        let resp = self
            .send_signed(Method::DELETE, &uri, Vec::new(), HeaderMap::new())
            .await?;
        if resp.status().is_success() || resp.status() == StatusCode::NOT_FOUND {
            Ok(())
        } else {
            let status = resp.status();
            Err(StorageError::Internal(format!(
                "S3/R2 DELETE failed ({status})"
            )))
        }
    }

    async fn available_disk_bytes(&self) -> Option<u64> {
        None
    }
}

async fn map_get_response(resp: reqwest::Response, key: &str) -> Result<Vec<u8>, StorageError> {
    if resp.status() == StatusCode::NOT_FOUND {
        return Err(StorageError::NotFound(format!("Object '{key}' not found")));
    }
    if !resp.status().is_success() {
        let status = resp.status();
        return Err(StorageError::Internal(format!(
            "S3/R2 GET failed ({status})"
        )));
    }
    resp.bytes()
        .await
        .map(|b| b.to_vec())
        .map_err(|e| StorageError::Internal(format!("S3/R2 read failed: {e}")))
}

fn aws_uri_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    const BLOCK_SIZE: usize = 64;
    let mut k = [0u8; BLOCK_SIZE];
    if key.len() > BLOCK_SIZE {
        k[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        k[..key.len()].copy_from_slice(key);
    }

    let mut o_key_pad = [0x5cu8; BLOCK_SIZE];
    let mut i_key_pad = [0x36u8; BLOCK_SIZE];
    for i in 0..BLOCK_SIZE {
        o_key_pad[i] ^= k[i];
        i_key_pad[i] ^= k[i];
    }

    let mut inner = Sha256::new();
    inner.update(i_key_pad);
    inner.update(data);
    let inner_hash = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(o_key_pad);
    outer.update(inner_hash);
    outer.finalize().into()
}

fn utc_timestamps() -> (String, String) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let days = secs / 86400;
    let tod = secs % 86400;
    let hour = tod / 3600;
    let min = (tod % 3600) / 60;
    let sec = tod % 60;
    let (year, month, day) = civil_from_days(days as i64);
    let date_stamp = format!("{:04}{:02}{:02}", year, month, day);
    let amz_date = format!("{}T{:02}{:02}{:02}Z", date_stamp, hour, min, sec);
    (amz_date, date_stamp)
}

fn civil_from_days(days_since_epoch: i64) -> (i64, u32, u32) {
    let z = days_since_epoch + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let year = y + if m <= 2 { 1 } else { 0 };
    (year, m, d)
}
