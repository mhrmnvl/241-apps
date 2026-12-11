use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, KeyInit, Mac};
use jiff::Timestamp;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use uuid::Uuid;

pub use crate::shared::{constant_time_eq, sha256_hex};

type HmacSha256 = Hmac<Sha256>;

const HEADER_JSON: &str = r#"{"alg":"HS256","typ":"JWT"}"#;
const MAX_PERMISSIONS_CLAIM_BYTES: usize = 3_000;

#[derive(Debug, Deserialize)]
struct JwtHeader {
    alg: String,
    #[serde(default)]
    crit: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JwtClaims {
    pub sub: String,
    #[serde(rename = "sessionId")]
    pub session_id: String,
    pub identifier: String,
    #[serde(rename = "type")]
    pub token_type: String,
    #[serde(default, rename = "roles", skip_serializing_if = "Vec::is_empty")]
    pub role_codes: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Vec<String>>,
    pub iat: i64,
    pub exp: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nbf: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jti: Option<String>,
}

#[derive(Clone)]
pub struct JwtManager {
    secret: String,
    access_ttl: Duration,
    refresh_ttl: Duration,
    absolute_session_ttl: Duration,
}

impl JwtManager {
    pub fn new(
        secret: String,
        access_ttl: Duration,
        refresh_ttl: Duration,
        absolute_session_ttl: Duration,
    ) -> Self {
        Self {
            secret,
            access_ttl,
            refresh_ttl,
            absolute_session_ttl,
        }
    }

    pub fn access_ttl_secs(&self) -> i64 {
        i64::try_from(self.access_ttl.as_secs()).unwrap_or(900)
    }

    pub fn refresh_ttl(&self) -> Duration {
        self.refresh_ttl
    }

    pub fn absolute_session_ttl(&self) -> Duration {
        self.absolute_session_ttl
    }

    pub fn sign_access(
        &self,
        sub: &str,
        session_id: &str,
        identifier: &str,
        role_codes: &[String],
        permissions: &[String],
    ) -> Result<String, AppError> {
        let now = Timestamp::now().as_second();
        self.encode(&JwtClaims {
            sub: sub.to_owned(),
            session_id: session_id.to_owned(),
            identifier: identifier.to_owned(),
            token_type: "access".to_owned(),
            role_codes: role_codes.to_vec(),
            permissions: fit_permissions_claim(permissions),
            iat: now,
            exp: now.saturating_add(self.access_ttl_secs()),
            nbf: None,
            jti: None,
        })
    }

    pub fn sign_refresh(
        &self,
        sub: &str,
        session_id: &str,
        identifier: &str,
    ) -> Result<String, AppError> {
        let now = Timestamp::now().as_second();
        let ttl = i64::try_from(self.refresh_ttl.as_secs()).unwrap_or(604_800);
        self.encode(&JwtClaims {
            sub: sub.to_owned(),
            session_id: session_id.to_owned(),
            identifier: identifier.to_owned(),
            token_type: "refresh".to_owned(),
            role_codes: Vec::new(),
            permissions: None,
            iat: now,
            exp: now.saturating_add(ttl),
            nbf: None,
            jti: Some(Uuid::new_v4().to_string()),
        })
    }

    pub fn verify_access(&self, token: &str, now_unix: i64) -> Result<JwtClaims, AppError> {
        self.verify_with_type(token, "access", now_unix)
    }

    pub fn verify_refresh(&self, token: &str, now_unix: i64) -> Result<JwtClaims, AppError> {
        self.verify_with_type(token, "refresh", now_unix)
    }

    fn encode(&self, claims: &JwtClaims) -> Result<String, AppError> {
        let h = URL_SAFE_NO_PAD.encode(HEADER_JSON.as_bytes());
        let p = URL_SAFE_NO_PAD
            .encode(serde_json::to_vec(claims).map_err(|err| AppError::internal(err.to_string()))?);
        let input = format!("{h}.{p}");
        let mut mac = HmacSha256::new_from_slice(self.secret.as_bytes())
            .map_err(|_| AppError::internal("invalid jwt hmac key"))?;
        mac.update(input.as_bytes());
        Ok(format!(
            "{input}.{}",
            URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes())
        ))
    }

    fn verify_with_type(
        &self,
        token: &str,
        expected_type: &str,
        now_unix: i64,
    ) -> Result<JwtClaims, AppError> {
        let mut parts = token.split('.');
        let (Some(h), Some(p), Some(s), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(invalid_token());
        };
        if h.is_empty() || p.is_empty() || s.is_empty() {
            return Err(invalid_token());
        }
        verify_header(h)?;
        let sig = URL_SAFE_NO_PAD.decode(s).map_err(|_| invalid_token())?;
        if sig.len() != 32 {
            return Err(invalid_token());
        }
        let mut mac = HmacSha256::new_from_slice(self.secret.as_bytes())
            .map_err(|_| AppError::internal("invalid jwt hmac key"))?;
        mac.update(h.as_bytes());
        mac.update(b".");
        mac.update(p.as_bytes());
        mac.verify_slice(&sig).map_err(|_| invalid_token())?;
        decode_and_check_claims(p, expected_type, now_unix)
    }
}

fn invalid_token() -> AppError {
    AppError::unauthorized("Token tidak valid")
}

fn verify_header(header_b64: &str) -> Result<(), AppError> {
    let bytes = URL_SAFE_NO_PAD
        .decode(header_b64)
        .map_err(|_| invalid_token())?;
    let header: JwtHeader = serde_json::from_slice(&bytes).map_err(|_| invalid_token())?;
    if header.alg != "HS256" || header.crit.is_some() {
        return Err(AppError::unauthorized("Algoritma token tidak didukung"));
    }
    Ok(())
}

fn decode_and_check_claims(
    payload_b64: &str,
    expected_type: &str,
    now_unix: i64,
) -> Result<JwtClaims, AppError> {
    let bytes = URL_SAFE_NO_PAD
        .decode(payload_b64)
        .map_err(|_| invalid_token())?;
    let claims: JwtClaims = serde_json::from_slice(&bytes).map_err(|_| invalid_token())?;
    if now_unix >= claims.exp {
        return Err(AppError::unauthorized("Token sudah kedaluwarsa"));
    }
    if claims.nbf.is_some_and(|nbf| now_unix < nbf) {
        return Err(AppError::unauthorized("Token belum aktif"));
    }
    if claims.token_type != expected_type || claims.sub.is_empty() || claims.session_id.is_empty() {
        return Err(invalid_token());
    }
    Ok(claims)
}

fn fit_permissions_claim(permissions: &[String]) -> Option<Vec<String>> {
    if permissions.is_empty() {
        return None;
    }
    let encoded_len = serde_json::to_vec(permissions).map(|b| b.len()).ok()?;
    (encoded_len <= MAX_PERMISSIONS_CLAIM_BYTES).then(|| permissions.to_vec())
}
