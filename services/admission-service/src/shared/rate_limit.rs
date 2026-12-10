use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::Json;
use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use platform_core::error::ErrorEnvelope;

pub const MAX_ENTRIES: usize = 10_000;

#[derive(Clone, Copy)]
struct WindowEntry {
    count: u32,
    expires_at: Instant,
}

#[derive(Clone)]
pub struct RegisterRateLimiter {
    window: Duration,
    limit: u32,
    trust_proxy: u32,
    max_entries: usize,
    buckets: Arc<Mutex<HashMap<String, WindowEntry>>>,
}

impl RegisterRateLimiter {
    pub fn new(window: Duration, limit: u32, trust_proxy: u32) -> Self {
        Self::with_max_entries(window, limit, trust_proxy, MAX_ENTRIES)
    }

    pub fn with_max_entries(
        window: Duration,
        limit: u32,
        trust_proxy: u32,
        max_entries: usize,
    ) -> Self {
        Self {
            window,
            limit: limit.max(1),
            trust_proxy,
            max_entries: max_entries.max(1),
            buckets: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn client_ip(&self, headers: &HeaderMap, peer_ip: Option<IpAddr>) -> String {
        if self.trust_proxy > 0 {
            let hops: Vec<&str> = headers
                .get_all("x-forwarded-for")
                .iter()
                .filter_map(|v| v.to_str().ok())
                .flat_map(|raw| raw.split(','))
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

    pub fn check(&self, headers: &HeaderMap, peer_ip: Option<IpAddr>) -> Result<(), Response> {
        let key = self.client_ip(headers, peer_ip);
        let now = Instant::now();
        let Ok(mut guard) = self.buckets.lock() else {
            return Ok(());
        };
        if !guard.contains_key(&key) && guard.len() >= self.max_entries {
            evict_entries(&mut guard, now, self.max_entries);
        }
        let entry = guard.entry(key).or_insert(WindowEntry {
            count: 0,
            expires_at: now + self.window,
        });
        if entry.expires_at <= now {
            entry.count = 0;
            entry.expires_at = now + self.window;
        }
        if entry.count >= self.limit {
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

    pub fn entry_count(&self) -> usize {
        self.buckets.lock().map_or(0, |g| g.len())
    }
}

fn evict_entries(map: &mut HashMap<String, WindowEntry>, now: Instant, max_entries: usize) {
    map.retain(|_, entry| entry.expires_at > now);
    while map.len() >= max_entries {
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
        message: "Terlalu banyak percobaan pendaftaran. Coba lagi sebentar lagi.".to_owned(),
        error: None,
        data: None,
    };
    let mut resp = (StatusCode::TOO_MANY_REQUESTS, Json(body)).into_response();
    if let Ok(val) = HeaderValue::from_str(&retry_after_secs.to_string()) {
        resp.headers_mut().insert("retry-after", val);
    }
    resp
}

pub struct OptionalPeerIp(pub Option<IpAddr>);

impl<S: Send + Sync> FromRequestParts<S> for OptionalPeerIp {
    type Rejection = std::convert::Infallible;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl std::future::Future<Output = Result<Self, Self::Rejection>> + Send {
        let ip = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ci| ci.0.ip());
        std::future::ready(Ok(Self(ip)))
    }
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use axum::body::to_bytes;
    use axum::http::{HeaderValue, StatusCode};
    use serde_json::Value;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[tokio::test]
    async fn allows_up_to_limit_and_returns_429_with_retry_after() -> TestResult {
        let limiter = RegisterRateLimiter::new(Duration::from_secs(60), 3, 0);
        let headers = HeaderMap::new();
        let peer = Some(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 10)));

        for _ in 0..3 {
            assert!(limiter.check(&headers, peer).is_ok());
        }
        let resp = limiter
            .check(&headers, peer)
            .err()
            .ok_or("expected 429 response")?;
        assert_eq!(resp.status(), StatusCode::TOO_MANY_REQUESTS);
        assert!(resp.headers().contains_key("retry-after"));
        let raw = to_bytes(resp.into_body(), usize::MAX).await?;
        let json: Value = serde_json::from_slice(&raw)?;
        assert_eq!(json["statusCode"], 429);
        assert_eq!(json["code"], "TOO_MANY_REQUESTS");
        Ok(())
    }

    #[test]
    fn bounds_bucket_map_to_configured_max_entries() {
        let cap = 8usize;
        let limiter = RegisterRateLimiter::with_max_entries(Duration::from_secs(60), 5, 0, cap);
        let headers = HeaderMap::new();
        for i in 0..25u8 {
            let peer = Some(IpAddr::V4(Ipv4Addr::new(10, 0, 0, i)));
            assert!(limiter.check(&headers, peer).is_ok());
            assert!(limiter.entry_count() <= cap);
        }
        assert_eq!(MAX_ENTRIES, 10_000);
    }

    #[test]
    fn resolves_xff_according_to_trust_proxy() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-forwarded-for",
            HeaderValue::from_static("198.51.100.7, 203.0.113.9, 10.0.0.1"),
        );
        let peer = Some(IpAddr::V4(Ipv4Addr::LOCALHOST));

        let no_proxy = RegisterRateLimiter::new(Duration::from_secs(60), 5, 0);
        assert_eq!(no_proxy.client_ip(&headers, peer), "127.0.0.1");

        let one_hop = RegisterRateLimiter::new(Duration::from_secs(60), 5, 1);
        assert_eq!(one_hop.client_ip(&headers, peer), "10.0.0.1");

        let two_hops = RegisterRateLimiter::new(Duration::from_secs(60), 5, 2);
        assert_eq!(two_hops.client_ip(&headers, peer), "203.0.113.9");
    }

    #[test]
    fn resolves_last_xff_header_preventing_multi_header_spoof_bypass() {
        let mut headers = HeaderMap::new();
        headers.append("x-forwarded-for", HeaderValue::from_static("198.51.100.1"));
        headers.append("x-forwarded-for", HeaderValue::from_static("203.0.113.44"));
        let peer = Some(IpAddr::V4(Ipv4Addr::LOCALHOST));

        let limiter = RegisterRateLimiter::new(Duration::from_secs(60), 2, 1);
        assert_eq!(limiter.client_ip(&headers, peer), "203.0.113.44");
        assert!(limiter.check(&headers, peer).is_ok());

        let mut forged_again = HeaderMap::new();
        forged_again.append(
            "x-forwarded-for",
            HeaderValue::from_static("198.51.100.99, 198.51.100.100"),
        );
        forged_again.append("x-forwarded-for", HeaderValue::from_static("203.0.113.44"));
        assert!(limiter.check(&forged_again, peer).is_ok());

        let mut forged_third = HeaderMap::new();
        forged_third.append("x-forwarded-for", HeaderValue::from_static("198.51.100.77"));
        forged_third.append("x-forwarded-for", HeaderValue::from_static("203.0.113.44"));
        let blocked = limiter.check(&forged_third, peer);
        assert!(blocked.is_err());
    }
}
