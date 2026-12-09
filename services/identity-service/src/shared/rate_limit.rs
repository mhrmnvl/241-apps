use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::Json;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use platform_core::error::ErrorEnvelope;

use crate::shared::jwt::sha256_hex;

const MAX_ENTRIES: usize = 10_000;

#[derive(Clone, Copy)]
struct WindowEntry {
    count: u32,
    expires_at: Instant,
}

#[derive(Clone)]
pub struct RateLimiter {
    default_ttl: Duration,
    default_limit: u32,
    auth_ttl: Duration,
    auth_limit: u32,
    trust_proxy: u32,
    buckets: Arc<Mutex<HashMap<String, WindowEntry>>>,
}

impl RateLimiter {
    pub fn new(
        default_ttl: Duration,
        default_limit: u32,
        auth_ttl: Duration,
        auth_limit: u32,
        trust_proxy: u32,
    ) -> Self {
        Self {
            default_ttl,
            default_limit,
            auth_ttl,
            auth_limit,
            trust_proxy,
            buckets: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn check_default(
        &self,
        headers: &HeaderMap,
        peer_ip: Option<IpAddr>,
    ) -> Result<(), Response> {
        let ip = self.client_ip(headers, peer_ip);
        let key = format!("def|{ip}");
        self.check_key(&key, self.default_ttl, self.default_limit)
    }

    pub fn check_auth(
        &self,
        headers: &HeaderMap,
        peer_ip: Option<IpAddr>,
        subject: Option<&str>,
    ) -> Result<(), Response> {
        let ip = self.client_ip(headers, peer_ip);
        let key = match subject.map(str::trim).filter(|s| !s.is_empty()) {
            Some(subj) => format!("auth|{ip}|{}", subj.to_ascii_lowercase()),
            None => format!("auth|{ip}"),
        };
        self.check_key(&key, self.auth_ttl, self.auth_limit)
    }

    pub fn client_ip(&self, headers: &HeaderMap, peer_ip: Option<IpAddr>) -> String {
        if self.trust_proxy > 0
            && let Some(raw_xff) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok())
        {
            let hops: Vec<&str> = raw_xff
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            if !hops.is_empty() {
                let idx = hops.len().saturating_sub(self.trust_proxy as usize);
                if let Some(ip) = hops.get(idx) {
                    return (*ip).to_owned();
                }
            }
        }
        peer_ip.map_or_else(|| "unknown".to_owned(), |ip| ip.to_string())
    }

    fn check_key(&self, key: &str, ttl: Duration, limit: u32) -> Result<(), Response> {
        let now = Instant::now();
        let Ok(mut guard) = self.buckets.lock() else {
            return Ok(());
        };
        if guard.len() >= MAX_ENTRIES {
            evict_entries(&mut guard, now);
        }
        let entry = guard.entry(key.to_owned()).or_insert(WindowEntry {
            count: 0,
            expires_at: now + ttl,
        });
        if entry.expires_at <= now {
            entry.count = 0;
            entry.expires_at = now + ttl;
        }
        if entry.count >= limit {
            let retry_after = entry
                .expires_at
                .saturating_duration_since(now)
                .as_secs()
                .max(1);
            return Err(too_many_requests_response(retry_after));
        }
        entry.count = entry.count.saturating_add(1);
        Ok(())
    }
}

fn evict_entries(map: &mut HashMap<String, WindowEntry>, now: Instant) {
    map.retain(|_, entry| entry.expires_at > now);
    while map.len() >= MAX_ENTRIES {
        let oldest = map
            .iter()
            .min_by_key(|(_, entry)| entry.expires_at)
            .map(|(k, _)| k.clone());
        let Some(oldest_key) = oldest else {
            break;
        };
        map.remove(&oldest_key);
    }
}

fn too_many_requests_response(retry_after_secs: u64) -> Response {
    let body = ErrorEnvelope {
        status_code: StatusCode::TOO_MANY_REQUESTS.as_u16(),
        code: Some("TOO_MANY_REQUESTS".to_owned()),
        message: "Terlalu banyak percobaan. Coba lagi sebentar lagi.".to_owned(),
        error: None,
        data: None,
    };
    let mut resp = (StatusCode::TOO_MANY_REQUESTS, Json(body)).into_response();
    if let Ok(val) = HeaderValue::from_str(&retry_after_secs.to_string()) {
        resp.headers_mut().insert("retry-after", val);
    }
    resp
}

pub fn auth_secret_subject(raw: &str) -> String {
    let digest = sha256_hex(raw);
    digest.get(..32).unwrap_or(&digest).to_owned()
}

pub struct OptionalPeerIp(pub Option<IpAddr>);

impl<S: Send + Sync> axum::extract::FromRequestParts<S> for OptionalPeerIp {
    type Rejection = std::convert::Infallible;

    fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        _state: &S,
    ) -> impl std::future::Future<Output = Result<Self, Self::Rejection>> + Send {
        let ip = parts
            .extensions
            .get::<axum::extract::ConnectInfo<std::net::SocketAddr>>()
            .map(|ci| ci.0.ip());
        std::future::ready(Ok(Self(ip)))
    }
}
