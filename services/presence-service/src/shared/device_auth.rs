use std::fmt::Write as _;

use axum::extract::FromRequestParts;
use axum::http::header::{AUTHORIZATION, COOKIE};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use cookie::time::Duration as CookieDuration;
use cookie::{Cookie, SameSite};
use platform_core::error::AppError;
use rand::Rng;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use uuid::Uuid;

use crate::state::PresenceState;

pub const DEVICE_TOKEN_COOKIE: &str = "presence_device";
const DEVICE_COOKIE_MAX_AGE_SECS: i64 = 34_560_000;
const DEVICE_COOKIE_PATH: &str = "/presence/scans";

#[derive(Debug, Clone)]
pub struct AuthenticatedDevice {
    pub id: Uuid,
    pub name: String,
}

#[derive(sqlx::FromRow)]
struct DeviceAuthRow {
    id: Uuid,
    name: String,
    token_hash: String,
    is_active: bool,
}

pub fn issue_device_token() -> (String, String) {
    let mut raw = [0u8; 32];
    rand::rng().fill_bytes(&mut raw);
    let plaintext = URL_SAFE_NO_PAD.encode(raw);
    let hash = hash_device_token(&plaintext);
    (plaintext, hash)
}

pub fn hash_device_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

pub fn verify_device_token(plaintext: &str, expected_hash: &str) -> bool {
    let actual_hash = hash_device_token(plaintext);
    bool::from(actual_hash.as_bytes().ct_eq(expected_hash.as_bytes()))
}

pub fn extract_bearer_token(headers: &HeaderMap) -> Option<String> {
    let raw = headers.get(AUTHORIZATION)?.to_str().ok()?.trim();
    let (scheme, token) = raw.split_once(char::is_whitespace)?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    let trimmed = token.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

fn strip_outer_quotes(raw: &str) -> &str {
    raw.strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(raw)
}

pub fn extract_device_cookie(headers: &HeaderMap) -> Option<String> {
    for raw in headers.get_all(COOKIE) {
        let Ok(header_str) = raw.to_str() else {
            continue;
        };
        for parsed in Cookie::split_parse(header_str) {
            let Ok(entry) = parsed else {
                continue;
            };
            if entry.name() != DEVICE_TOKEN_COOKIE {
                continue;
            }
            let val = strip_outer_quotes(entry.value().trim());
            if !val.is_empty() {
                return Some(val.to_owned());
            }
            return None;
        }
    }
    None
}

fn build_cookie_header(
    cookie_secure: bool,
    value: &str,
    max_age_secs: i64,
) -> Result<HeaderValue, AppError> {
    let mut builder = Cookie::build((DEVICE_TOKEN_COOKIE.to_owned(), value.to_owned()))
        .http_only(true)
        .same_site(SameSite::Strict)
        .path(DEVICE_COOKIE_PATH)
        .max_age(CookieDuration::seconds(max_age_secs.max(0)));
    if cookie_secure {
        builder = builder.secure(true);
    }
    HeaderValue::from_str(&builder.build().to_string())
        .map_err(|err| AppError::internal(err.to_string()))
}

pub fn build_device_cookie(cookie_secure: bool, token: &str) -> Result<HeaderValue, AppError> {
    build_cookie_header(cookie_secure, token, DEVICE_COOKIE_MAX_AGE_SECS)
}

pub fn build_clear_device_cookie(cookie_secure: bool) -> Result<HeaderValue, AppError> {
    build_cookie_header(cookie_secure, "", 0)
}

impl FromRequestParts<PresenceState> for AuthenticatedDevice {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &PresenceState,
    ) -> Result<Self, Self::Rejection> {
        let token = extract_bearer_token(&parts.headers)
            .or_else(|| extract_device_cookie(&parts.headers))
            .ok_or_else(|| AppError::unauthorized("Token perangkat diperlukan"))?;
        let token_hash = hash_device_token(&token);
        let row = sqlx::query_as::<_, DeviceAuthRow>(
            "SELECT id, name, token_hash, is_active \
             FROM presence_devices \
             WHERE token_hash = $1 AND deleted_at IS NULL \
             LIMIT 1",
        )
        .bind(&token_hash)
        .fetch_optional(&state.pool)
        .await?;
        let Some(device) = row else {
            return Err(AppError::unauthorized(
                "Perangkat tidak ditemukan atau token tidak valid",
            ));
        };
        if !verify_device_token(&token, &device.token_hash) || !device.is_active {
            return Err(AppError::unauthorized(
                "Perangkat tidak aktif atau token tidak valid",
            ));
        }
        Ok(Self {
            id: device.id,
            name: device.name,
        })
    }
}
