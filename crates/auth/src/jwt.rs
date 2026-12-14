use crate::error::FirebaseError;
use crate::store::AuthUser;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirebaseClaimInfo {
    pub sign_in_provider: String,
    pub identities: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirebaseClaims {
    pub iss: String,
    pub aud: String,
    pub sub: String,
    pub user_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_verified: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub firebase: FirebaseClaimInfo,
    pub iat: u64,
    pub exp: u64,
    #[serde(flatten, default)]
    pub custom_claims: serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
struct JwtHeader {
    alg: String,
    typ: String,
}

#[derive(Clone)]
pub struct JwtManager {
    secret: Vec<u8>,
}

impl JwtManager {
    pub fn new(secret: Vec<u8>) -> Self {
        Self { secret }
    }

    pub fn issue_id_token(
        &self,
        project_id: &str,
        user: &AuthUser,
        sign_in_provider: &str,
        ttl_secs: u64,
    ) -> anyhow::Result<String> {
        let now = now_secs();
        let mut identities = serde_json::Map::new();
        if let Some(ref email) = user.email {
            identities.insert("email".to_string(), serde_json::json!([email]));
        }
        if let Some(ref phone) = user.phone_number {
            identities.insert("phone".to_string(), serde_json::json!([phone]));
        }

        let mut filtered_claims = serde_json::Map::new();
        for (k, v) in &user.custom_claims {
            if !matches!(
                k.as_str(),
                "iss"
                    | "aud"
                    | "sub"
                    | "user_id"
                    | "iat"
                    | "exp"
                    | "firebase"
                    | "email"
                    | "email_verified"
                    | "phone_number"
                    | "name"
            ) {
                filtered_claims.insert(k.clone(), v.clone());
            }
        }

        let claims = FirebaseClaims {
            iss: format!("https://securetoken.google.com/{}", project_id),
            aud: project_id.to_string(),
            sub: user.uid.clone(),
            user_id: user.uid.clone(),
            email: user.email.clone(),
            email_verified: user.email.as_ref().map(|_| user.email_verified),
            phone_number: user.phone_number.clone(),
            name: user.display_name.clone(),
            firebase: FirebaseClaimInfo {
                sign_in_provider: sign_in_provider.to_string(),
                identities: serde_json::Value::Object(identities),
            },
            iat: now,
            exp: now + ttl_secs,
            custom_claims: filtered_claims,
        };

        let header = JwtHeader {
            alg: "HS256".to_string(),
            typ: "JWT".to_string(),
        };

        let header_b64 = base64url_encode(&serde_json::to_vec(&header)?);
        let claims_b64 = base64url_encode(&serde_json::to_vec(&claims)?);
        let signing_input = format!("{}.{}", header_b64, claims_b64);
        let sig = hmac_sha256(&self.secret, signing_input.as_bytes());
        let sig_b64 = base64url_encode(&sig);

        Ok(format!("{}.{}", signing_input, sig_b64))
    }

    pub fn verify_id_token(&self, token: &str) -> Result<FirebaseClaims, FirebaseError> {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 {
            return Err(FirebaseError::invalid_id_token());
        }

        let header_bytes =
            base64url_decode(parts[0]).map_err(|_| FirebaseError::invalid_id_token())?;
        let header: JwtHeader =
            serde_json::from_slice(&header_bytes).map_err(|_| FirebaseError::invalid_id_token())?;
        if header.alg != "HS256" {
            return Err(FirebaseError::invalid_id_token());
        }

        let signing_input = format!("{}.{}", parts[0], parts[1]);
        let expected_sig = hmac_sha256(&self.secret, signing_input.as_bytes());
        let actual_sig =
            base64url_decode(parts[2]).map_err(|_| FirebaseError::invalid_id_token())?;

        if !constant_time_eq(&expected_sig, &actual_sig) {
            return Err(FirebaseError::invalid_id_token());
        }

        let claims_bytes =
            base64url_decode(parts[1]).map_err(|_| FirebaseError::invalid_id_token())?;
        let claims: FirebaseClaims =
            serde_json::from_slice(&claims_bytes).map_err(|_| FirebaseError::invalid_id_token())?;

        if claims.exp <= now_secs() {
            return Err(FirebaseError::token_expired());
        }

        Ok(claims)
    }
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    const BLOCK_SIZE: usize = 64;
    let mut k = [0u8; BLOCK_SIZE];
    if key.len() > BLOCK_SIZE {
        let hashed = Sha256::digest(key);
        k[..32].copy_from_slice(&hashed);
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

const B64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

pub(crate) fn base64url_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity((input.len() * 4).div_ceil(3));
    let mut i = 0;
    while i < input.len() {
        let b0 = input[i] as u32;
        let b1 = if i + 1 < input.len() {
            input[i + 1] as u32
        } else {
            0
        };
        let b2 = if i + 2 < input.len() {
            input[i + 2] as u32
        } else {
            0
        };
        let triple = (b0 << 16) | (b1 << 8) | b2;

        out.push(B64_TABLE[((triple >> 18) & 0x3f) as usize] as char);
        out.push(B64_TABLE[((triple >> 12) & 0x3f) as usize] as char);
        if i + 1 < input.len() {
            out.push(B64_TABLE[((triple >> 6) & 0x3f) as usize] as char);
        }
        if i + 2 < input.len() {
            out.push(B64_TABLE[(triple & 0x3f) as usize] as char);
        }
        i += 3;
    }
    out
}

fn decode_val(c: u8) -> Result<u8, ()> {
    match c {
        b'A'..=b'Z' => Ok(c - b'A'),
        b'a'..=b'z' => Ok(c - b'a' + 26),
        b'0'..=b'9' => Ok(c - b'0' + 52),
        b'-' => Ok(62),
        b'_' => Ok(63),
        _ => Err(()),
    }
}

pub(crate) fn base64url_decode(input: &str) -> Result<Vec<u8>, ()> {
    let bytes = input.as_bytes();
    if bytes.len() % 4 == 1 {
        return Err(());
    }
    let mut out = Vec::with_capacity((bytes.len() * 3) / 4);
    let mut i = 0;
    while i < bytes.len() {
        let v0 = decode_val(bytes[i])? as u32;
        let v1 = decode_val(bytes[i + 1])? as u32;
        let v2 = if i + 2 < bytes.len() {
            decode_val(bytes[i + 2])? as u32
        } else {
            0
        };
        let v3 = if i + 3 < bytes.len() {
            decode_val(bytes[i + 3])? as u32
        } else {
            0
        };

        let triple = (v0 << 18) | (v1 << 12) | (v2 << 6) | v3;
        out.push(((triple >> 16) & 0xff) as u8);
        if i + 2 < bytes.len() {
            out.push(((triple >> 8) & 0xff) as u8);
        }
        if i + 3 < bytes.len() {
            out.push((triple & 0xff) as u8);
        }
        i += 4;
    }
    Ok(out)
}
