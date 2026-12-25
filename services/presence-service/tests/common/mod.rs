#![allow(dead_code, reason = "shared across integration test binaries")]

pub(crate) mod calendar;

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, HeaderName, Method, Request, StatusCode};
use calendar::MockSchoolCalendar;
use jiff::Timestamp;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry, HttpAuditLogClient};
use platform_core::error::AppError;
use platform_core::identity::{HttpIdentityClient, Identity, IdentityCacheConfig, IdentityPort};
use platform_core::service_client::ServiceClient;
use platform_core::time::jakarta_tz;
use presence_service::app::build_router;
use presence_service::clients::profile_lookup::{
    HttpProfileLookup, ProfileLookupPort, ProfileSummary,
};
use presence_service::clients::school_calendar::{HttpSchoolCalendar, SchoolCalendarPort};
use presence_service::shared::clock::ClockPort;
use presence_service::state::PresenceState;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::RwLock;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, Request as WireRequest, Respond, ResponseTemplate};

pub(crate) type TestResult = Result<(), Box<dyn std::error::Error>>;

pub(crate) const TEST_PROVISIONING_TOKEN: &str = "test-provisioning-token";

pub(crate) struct FixedClock {
    now: Mutex<Timestamp>,
}

impl FixedClock {
    pub(crate) fn new(now: Timestamp) -> Self {
        Self {
            now: Mutex::new(now),
        }
    }

    pub(crate) fn set(&self, now: Timestamp) {
        *self.now.lock().unwrap_or_else(PoisonError::into_inner) = now;
    }

    pub(crate) fn advance(&self, delta: jiff::SignedDuration) {
        let mut guard = self.now.lock().unwrap_or_else(PoisonError::into_inner);
        *guard += delta;
    }
}

impl ClockPort for FixedClock {
    fn now(&self) -> Timestamp {
        *self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Default)]
pub(crate) struct StubIdentityPort {
    tokens: RwLock<HashMap<String, Identity>>,
    fail_503: AtomicBool,
}

impl StubIdentityPort {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) async fn insert(&self, token: &str, identity: Identity) {
        self.tokens.write().await.insert(token.to_owned(), identity);
    }

    pub(crate) async fn grant(&self, token: &str, permissions: &[&str]) -> Uuid {
        let user_id = Uuid::new_v4();
        self.insert(
            token,
            Identity {
                user_id: user_id.to_string(),
                username: format!("user-{token}"),
                session_id: format!("sess-{token}"),
                roles: Vec::new(),
                permissions: permissions.iter().map(|p| (*p).to_owned()).collect(),
            },
        )
        .await;
        user_id
    }

    pub(crate) fn set_fail_503(&self, fail: bool) {
        self.fail_503.store(fail, Ordering::SeqCst);
    }
}

#[async_trait]
impl IdentityPort for StubIdentityPort {
    async fn resolve(&self, access_token: &str) -> Result<Option<Identity>, AppError> {
        if self.fail_503.load(Ordering::SeqCst) {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        Ok(self.tokens.read().await.get(access_token).cloned())
    }
}

#[derive(Default)]
pub(crate) struct MockProfileLookup {
    profiles: RwLock<HashMap<Uuid, ProfileSummary>>,
    fail_503: AtomicBool,
    calls: AtomicUsize,
}

impl MockProfileLookup {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) async fn insert(&self, profile: ProfileSummary) {
        self.profiles.write().await.insert(profile.user_id, profile);
    }

    pub(crate) fn call_count(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }

    pub(crate) fn set_fail_503(&self, fail: bool) {
        self.fail_503.store(fail, Ordering::SeqCst);
    }
}

#[async_trait]
impl ProfileLookupPort for MockProfileLookup {
    async fn resolve_profiles(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, ProfileSummary>, AppError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.fail_503.load(Ordering::SeqCst) {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        let guard = self.profiles.read().await;
        let mut out = HashMap::new();
        for id in user_ids {
            if let Some(profile) = guard.get(id) {
                out.insert(*id, profile.clone());
            }
        }
        Ok(out)
    }
}

#[derive(Default)]
pub(crate) struct MockAuditLogClient {
    entries: RwLock<Vec<AuditLogEntry>>,
    fail_503: AtomicBool,
}

impl MockAuditLogClient {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) async fn entries(&self) -> Vec<AuditLogEntry> {
        self.entries.read().await.clone()
    }

    pub(crate) fn set_fail_503(&self, fail: bool) {
        self.fail_503.store(fail, Ordering::SeqCst);
    }
}

#[async_trait]
impl AuditLogClient for MockAuditLogClient {
    async fn create(&self, entry: AuditLogEntry) -> Result<(), AppError> {
        if self.fail_503.load(Ordering::SeqCst) {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        self.entries.write().await.push(entry);
        Ok(())
    }
}

pub(crate) struct TestHarness {
    pub pool: PgPool,
    pub state: PresenceState,
    pub router: Router,
    pub clock: Arc<FixedClock>,
    pub identity: Arc<StubIdentityPort>,
    pub profile_lookup: Arc<MockProfileLookup>,
    pub audit_log: Arc<MockAuditLogClient>,
    pub calendar: Arc<MockSchoolCalendar>,
}

impl TestHarness {
    pub(crate) fn new(pool: PgPool) -> Self {
        let clock = Arc::new(FixedClock::new(Timestamp::now()));
        let identity = Arc::new(StubIdentityPort::new());
        let profile_lookup = Arc::new(MockProfileLookup::new());
        let audit_log = Arc::new(MockAuditLogClient::new());
        let calendar = Arc::new(MockSchoolCalendar::default());
        let state = PresenceState {
            pool: pool.clone(),
            tz: jakarta_tz(),
            provisioning_token: TEST_PROVISIONING_TOKEN.to_owned(),
            bulk_request_timeout: Duration::from_secs(60),
            cookie_secure: false,
            identity: Arc::clone(&identity) as Arc<dyn IdentityPort>,
            audit_log: Arc::clone(&audit_log) as Arc<dyn AuditLogClient>,
            profile_lookup: Arc::clone(&profile_lookup) as Arc<dyn ProfileLookupPort>,
            school_calendar: Arc::clone(&calendar) as Arc<dyn SchoolCalendarPort>,
            clock: Arc::clone(&clock) as Arc<dyn ClockPort>,
        };
        let router = build_router(state.clone());
        Self {
            pool,
            state,
            router,
            clock,
            identity,
            profile_lookup,
            audit_log,
            calendar,
        }
    }

    pub(crate) fn with_wiremock(
        pool: PgPool,
        mock_uri: &str,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let clock = Arc::new(FixedClock::new(Timestamp::now()));
        let http = ServiceClient::build_http_client()?;
        let timeout = Duration::from_secs(3);
        let client = ServiceClient::new(http.clone(), TEST_PROVISIONING_TOKEN.to_owned(), timeout);
        let state = PresenceState {
            pool: pool.clone(),
            tz: jakarta_tz(),
            provisioning_token: TEST_PROVISIONING_TOKEN.to_owned(),
            bulk_request_timeout: Duration::from_secs(60),
            cookie_secure: false,
            identity: Arc::new(HttpIdentityClient::new(
                http.clone(),
                mock_uri,
                TEST_PROVISIONING_TOKEN.to_owned(),
                IdentityCacheConfig {
                    ttl: Duration::ZERO,
                    ..IdentityCacheConfig::default()
                },
            )),
            audit_log: Arc::new(HttpAuditLogClient::new(
                http,
                mock_uri,
                TEST_PROVISIONING_TOKEN.to_owned(),
                timeout,
            )),
            profile_lookup: Arc::new(HttpProfileLookup::with_max_entries(
                client.clone(),
                mock_uri.to_owned(),
                Duration::ZERO,
                0,
            )),
            school_calendar: Arc::new(HttpSchoolCalendar::new(client, mock_uri, Duration::ZERO)),
            clock: Arc::clone(&clock) as Arc<dyn ClockPort>,
        };
        let router = build_router(state.clone());
        Ok(Self {
            pool,
            state,
            router,
            clock,
            identity: Arc::new(StubIdentityPort::new()),
            profile_lookup: Arc::new(MockProfileLookup::new()),
            audit_log: Arc::new(MockAuditLogClient::new()),
            calendar: Arc::new(MockSchoolCalendar::default()),
        })
    }
}

pub(crate) fn make_app(pool: PgPool, mock_uri: &str) -> Result<Router, Box<dyn std::error::Error>> {
    Ok(TestHarness::with_wiremock(pool, mock_uri)?.router)
}

pub(crate) async fn send_request_raw(
    app: &Router,
    method: Method,
    uri: &str,
    headers: &[(HeaderName, String)],
    body: Option<Value>,
) -> Result<(StatusCode, HeaderMap, Vec<u8>), Box<dyn std::error::Error>> {
    let mut builder = Request::builder().method(method).uri(uri);
    for (name, value) in headers {
        builder = builder.header(name, value);
    }
    let payload = if let Some(val) = body {
        builder = builder.header("content-type", "application/json");
        Body::from(serde_json::to_vec(&val)?)
    } else {
        Body::empty()
    };
    let resp = app.clone().oneshot(builder.body(payload)?).await?;
    let status = resp.status();
    let resp_headers = resp.headers().clone();
    let bytes = to_bytes(resp.into_body(), 4 * 1024 * 1024).await?.to_vec();
    Ok((status, resp_headers, bytes))
}

pub(crate) async fn send_request(
    app: &Router,
    method: Method,
    uri: &str,
    headers: &[(HeaderName, String)],
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let (status, _, bytes) = send_request_raw(app, method, uri, headers, body).await?;
    let parsed: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, parsed))
}

pub(crate) async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    bearer: Option<&str>,
    prov: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut headers = Vec::new();
    if let Some(tok) = bearer {
        headers.push((
            HeaderName::from_static("authorization"),
            format!("Bearer {tok}"),
        ));
    }
    if let Some(tok) = prov {
        headers.push((
            HeaderName::from_static("x-provisioning-token"),
            tok.to_owned(),
        ));
    }
    send_request(app, method, uri, &headers, body).await
}

pub(crate) async fn mock_introspect(
    server: &MockServer,
    token: &str,
    user_id: Uuid,
    permissions: &[&str],
) {
    let expected_token = token.to_owned();
    let perms: Vec<String> = permissions.iter().map(|p| (*p).to_owned()).collect();
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .and(header("x-provisioning-token", TEST_PROVISIONING_TOKEN))
        .respond_with(move |req: &WireRequest| {
            let Ok(payload) = serde_json::from_slice::<Value>(&req.body) else {
                return ResponseTemplate::new(400);
            };
            let active =
                payload.get("token").and_then(Value::as_str) == Some(expected_token.as_str());
            if active {
                ResponseTemplate::new(200).set_body_json(json!({
                    "data": {
                        "active": true,
                        "userId": user_id.to_string(),
                        "username": format!("id-{user_id}"),
                        "sessionId": "sess-test",
                        "roles": [],
                        "permissions": perms
                    }
                }))
            } else {
                ResponseTemplate::new(200).set_body_json(json!({
                    "data": { "active": false }
                }))
            }
        })
        .mount(server)
        .await;
}

struct BatchProfileResponder;

impl Respond for BatchProfileResponder {
    fn respond(&self, req: &WireRequest) -> ResponseTemplate {
        let Ok(payload) = serde_json::from_slice::<Value>(&req.body) else {
            return ResponseTemplate::new(400);
        };
        let Some(ids) = payload.get("userIds").and_then(Value::as_array) else {
            return ResponseTemplate::new(400);
        };
        let rows: Vec<Value> = ids
            .iter()
            .enumerate()
            .filter_map(|(idx, val)| {
                let uid = val.as_str().and_then(|s| Uuid::parse_str(s).ok())?;
                Some(json!({
                    "userId": uid,
                    "username": format!("usr-{idx:04}"),
                    "isActive": true,
                    "name": format!("Pengguna {idx}"),
                    "avatarStorageKey": Value::Null
                }))
            })
            .collect();
        ResponseTemplate::new(200).set_body_json(json!({ "data": rows }))
    }
}

pub(crate) async fn mock_neighbours(server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .and(header("x-provisioning-token", TEST_PROVISIONING_TOKEN))
        .respond_with(BatchProfileResponder)
        .mount(server)
        .await;
    calendar::mock_empty_calendar(server).await;
}

pub(crate) async fn mock_audit_log(server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .and(header("x-provisioning-token", TEST_PROVISIONING_TOKEN))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "statusCode": 201,
            "message": "Success",
            "data": { "recorded": true }
        })))
        .mount(server)
        .await;
}
