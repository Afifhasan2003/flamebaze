use crate::error::FirebaseError;
use crate::jwt::base64url_decode;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Deserialize)]
pub struct GoogleJwk {
    pub kid: String,
    pub kty: String,
    #[serde(default)]
    pub alg: Option<String>,
    pub n: String,
    pub e: String,
}

#[derive(Debug, Deserialize)]
struct JwksDocument {
    keys: Vec<GoogleJwk>,
}

#[derive(Clone, Default)]
pub struct GoogleJwksCache {
    keys: Arc<RwLock<HashMap<String, GoogleJwk>>>,
}

impl GoogleJwksCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load_jwks_json(&self, json: &str) -> anyhow::Result<usize> {
        let doc: JwksDocument = serde_json::from_str(json)?;
        let mut guard = self
            .keys
            .write()
            .map_err(|e| anyhow::anyhow!("JWKS lock poisoned: {}", e))?;
        guard.clear();
        for key in doc.keys {
            if key.kty == "RSA" {
                guard.insert(key.kid.clone(), key);
            }
        }
        Ok(guard.len())
    }

    pub fn get(&self, kid: &str) -> Option<GoogleJwk> {
        self.keys.read().ok()?.get(kid).cloned()
    }
}

#[derive(Debug, Deserialize)]
struct GoogleJwtHeader {
    alg: String,
    kid: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GoogleIdTokenClaims {
    pub iss: String,
    pub aud: String,
    pub sub: String,
    pub email: Option<String>,
    pub email_verified: Option<bool>,
    pub name: Option<String>,
    pub picture: Option<String>,
    pub exp: u64,
}

pub fn verify_google_id_token(
    token: &str,
    expected_client_id: &str,
    jwks: &GoogleJwksCache,
    allow_mock_oauth: bool,
) -> Result<GoogleIdTokenClaims, FirebaseError> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Err(FirebaseError::invalid_idp_response(
            "Malformed Google ID token",
        ));
    }

    let header_bytes = base64url_decode(parts[0])
        .map_err(|_| FirebaseError::invalid_idp_response("Invalid JWT header encoding"))?;
    let header: GoogleJwtHeader = serde_json::from_slice(&header_bytes)
        .map_err(|_| FirebaseError::invalid_idp_response("Invalid JWT header JSON"))?;

    let claims_bytes = base64url_decode(parts[1])
        .map_err(|_| FirebaseError::invalid_idp_response("Invalid JWT claims encoding"))?;
    let claims: GoogleIdTokenClaims = serde_json::from_slice(&claims_bytes)
        .map_err(|_| FirebaseError::invalid_idp_response("Invalid JWT claims JSON"))?;

    if claims.iss != "https://accounts.google.com" && claims.iss != "accounts.google.com" {
        return Err(FirebaseError::invalid_idp_response("Invalid Google issuer"));
    }

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    if claims.exp <= now {
        return Err(FirebaseError::invalid_idp_response(
            "Google ID token expired",
        ));
    }

    if claims.sub.trim().is_empty() {
        return Err(FirebaseError::invalid_idp_response("Missing subject claim"));
    }

    if !expected_client_id.trim().is_empty() && claims.aud != expected_client_id.trim() {
        return Err(FirebaseError::invalid_idp_response("Audience mismatch"));
    }

    if header.alg == "RS256" {
        let kid = header
            .kid
            .as_deref()
            .ok_or_else(|| FirebaseError::invalid_idp_response("Missing key id (kid)"))?;
        if let Some(jwk) = jwks.get(kid) {
            let signing_input = format!("{}.{}", parts[0], parts[1]);
            let sig = base64url_decode(parts[2])
                .map_err(|_| FirebaseError::invalid_idp_response("Invalid signature encoding"))?;
            verify_rs256_pkcs1_v15(signing_input.as_bytes(), &sig, &jwk)?;
            return Ok(claims);
        }
        if allow_mock_oauth {
            return Ok(claims);
        }
        return Err(FirebaseError::invalid_idp_response(
            "Unknown Google JWKS key id",
        ));
    }

    if allow_mock_oauth {
        return Ok(claims);
    }

    Err(FirebaseError::invalid_idp_response(
        "Unsupported Google ID token algorithm",
    ))
}

/// Verifies an RS256 (RSASSA-PKCS1-v1_5 with SHA-256) signature against an RSA JWK.
fn verify_rs256_pkcs1_v15(
    message: &[u8],
    signature: &[u8],
    jwk: &GoogleJwk,
) -> Result<(), FirebaseError> {
    let n_bytes = base64url_decode(&jwk.n)
        .map_err(|_| FirebaseError::invalid_idp_response("Invalid JWK modulus"))?;
    let e_bytes = base64url_decode(&jwk.e)
        .map_err(|_| FirebaseError::invalid_idp_response("Invalid JWK exponent"))?;

    if signature.len() != n_bytes.len() || n_bytes.is_empty() {
        return Err(FirebaseError::invalid_idp_response(
            "Invalid RSA signature length",
        ));
    }

    let n = BigUint::from_be_bytes(&n_bytes);
    let e = BigUint::from_be_bytes(&e_bytes);
    let s = BigUint::from_be_bytes(signature);

    if s >= n {
        return Err(FirebaseError::invalid_idp_response(
            "Signature out of range",
        ));
    }

    let em_uint = s.modpow(&e, &n);
    let em = em_uint.to_be_bytes_padded(n_bytes.len());

    // PKCS#1 v1.5 DigestInfo prefix for SHA-256 (DER encoded)
    const SHA256_DIGEST_INFO: &[u8] = &[
        0x30, 0x31, 0x30, 0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01,
        0x05, 0x00, 0x04, 0x20,
    ];
    let digest = Sha256::digest(message);
    let t_len = SHA256_DIGEST_INFO.len() + digest.len();
    if em.len() < t_len + 11 {
        return Err(FirebaseError::invalid_idp_response("RSA modulus too small"));
    }

    let ps_len = em.len() - t_len - 3;
    if em[0] != 0x00 || em[1] != 0x01 || em[2 + ps_len] != 0x00 {
        return Err(FirebaseError::invalid_idp_response(
            "Invalid PKCS#1 v1.5 padding",
        ));
    }
    if em[2..2 + ps_len].iter().any(|&b| b != 0xff) {
        return Err(FirebaseError::invalid_idp_response(
            "Invalid PKCS#1 v1.5 padding bytes",
        ));
    }

    let t_start = 3 + ps_len;
    if &em[t_start..t_start + SHA256_DIGEST_INFO.len()] != SHA256_DIGEST_INFO
        || &em[t_start + SHA256_DIGEST_INFO.len()..] != digest.as_slice()
    {
        return Err(FirebaseError::invalid_idp_response(
            "Invalid Google ID token signature",
        ));
    }

    Ok(())
}

/// Minimal little-endian `u32`-limb big unsigned integer for RSA verification (`s^e mod n`).
#[derive(Clone, Debug, PartialEq, Eq)]
struct BigUint {
    limbs: Vec<u32>,
}

impl BigUint {
    fn zero() -> Self {
        Self { limbs: Vec::new() }
    }

    fn one() -> Self {
        Self { limbs: vec![1] }
    }

    fn from_be_bytes(bytes: &[u8]) -> Self {
        let mut limbs = Vec::with_capacity(bytes.len().div_ceil(4));
        let mut i = bytes.len();
        while i > 0 {
            let start = i.saturating_sub(4);
            let mut buf = [0u8; 4];
            let slice = &bytes[start..i];
            buf[4 - slice.len()..].copy_from_slice(slice);
            limbs.push(u32::from_be_bytes(buf));
            i = start;
        }
        let mut res = Self { limbs };
        res.trim();
        res
    }

    fn to_be_bytes_padded(&self, len: usize) -> Vec<u8> {
        let mut out = vec![0u8; len];
        for (idx, &limb) in self.limbs.iter().enumerate() {
            let bytes = limb.to_be_bytes();
            let base = len.saturating_sub((idx + 1) * 4);
            for (j, &b) in bytes.iter().enumerate() {
                let pos = len.saturating_sub(idx * 4 + (4 - j));
                if pos < len && idx * 4 + (3 - j) < len {
                    out[pos] = b;
                }
            }
            let _ = base;
        }
        out
    }

    fn trim(&mut self) {
        while self.limbs.last() == Some(&0) {
            self.limbs.pop();
        }
    }

    fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }

    fn bit(&self, idx: usize) -> bool {
        let limb = idx / 32;
        let bit = idx % 32;
        limb < self.limbs.len() && ((self.limbs[limb] >> bit) & 1) == 1
    }

    fn bit_len(&self) -> usize {
        if let Some(&last) = self.limbs.last() {
            (self.limbs.len() - 1) * 32 + (32 - last.leading_zeros() as usize)
        } else {
            0
        }
    }

    fn shl1_add_bit(&mut self, bit: bool) {
        let mut carry = if bit { 1u32 } else { 0u32 };
        for limb in &mut self.limbs {
            let next_carry = *limb >> 31;
            *limb = (*limb << 1) | carry;
            carry = next_carry;
        }
        if carry != 0 {
            self.limbs.push(carry);
        }
    }

    fn sub_assign(&mut self, other: &Self) {
        let mut borrow: i64 = 0;
        for i in 0..self.limbs.len() {
            let a = self.limbs[i] as i64;
            let b = other.limbs.get(i).copied().unwrap_or(0) as i64;
            let diff = a - b - borrow;
            if diff < 0 {
                self.limbs[i] = (diff + (1i64 << 32)) as u32;
                borrow = 1;
            } else {
                self.limbs[i] = diff as u32;
                borrow = 0;
            }
        }
        self.trim();
    }

    fn mul_mod(&self, other: &Self, modulus: &Self) -> Self {
        let mut prod = vec![0u64; self.limbs.len() + other.limbs.len()];
        for (i, &a) in self.limbs.iter().enumerate() {
            let mut carry = 0u64;
            for (j, &b) in other.limbs.iter().enumerate() {
                let acc = prod[i + j] + (a as u64) * (b as u64) + carry;
                prod[i + j] = acc & 0xffff_ffff;
                carry = acc >> 32;
            }
            prod[i + other.limbs.len()] += carry;
        }
        let mut full = Self {
            limbs: prod.into_iter().map(|v| v as u32).collect(),
        };
        full.trim();
        full.rem(modulus)
    }

    fn rem(&self, modulus: &Self) -> Self {
        if self < modulus {
            return self.clone();
        }
        let mut r = Self::zero();
        let bits = self.bit_len();
        for i in (0..bits).rev() {
            r.shl1_add_bit(self.bit(i));
            if &r >= modulus {
                r.sub_assign(modulus);
            }
        }
        r
    }

    fn modpow(&self, exp: &Self, modulus: &Self) -> Self {
        if modulus.is_zero() {
            return Self::zero();
        }
        let mut result = Self::one().rem(modulus);
        let mut base = self.rem(modulus);
        let bits = exp.bit_len();
        for i in 0..bits {
            if exp.bit(i) {
                result = result.mul_mod(&base, modulus);
            }
            base = base.mul_mod(&base, modulus);
        }
        result
    }
}

impl PartialOrd for BigUint {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for BigUint {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match self.limbs.len().cmp(&other.limbs.len()) {
            std::cmp::Ordering::Equal => {
                for (a, b) in self.limbs.iter().rev().zip(other.limbs.iter().rev()) {
                    match a.cmp(b) {
                        std::cmp::Ordering::Equal => continue,
                        ord => return ord,
                    }
                }
                std::cmp::Ordering::Equal
            }
            ord => ord,
        }
    }
}
