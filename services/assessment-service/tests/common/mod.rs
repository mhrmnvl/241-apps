#![allow(dead_code, reason = "shared across integration tests")]

pub(crate) mod semesters;

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use assessment_service::clients::academic_lookup::HttpAcademicLookup;
use assessment_service::clients::employee_lookup::HttpEmployeeLookup;
use assessment_service::clients::enrollment_lookup::HttpEnrollmentLookup;
use assessment_service::clients::presence_lookup::HttpPresenceLookup;
use assessment_service::clients::profile_lookup::HttpProfileLookup;
use assessment_service::clients::student_identity::HttpStudentIdentity;
use assessment_service::config::RdmPushConfig;
use assessment_service::modules::rdm::gateway::UnconfiguredRdmGateway;
use assessment_service::modules::rdm::push_lock::SingleFlightPushLock;
use assessment_service::state::AssessmentState;
use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use platform_core::audit_log::{AuditLogClient, AuditLogEntry, HttpAuditLogClient};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::service_client::ServiceClient;
use platform_core::time::jakarta_tz;
use serde_json::Value;
use sqlx::PgPool;
use tokio::sync::RwLock;
use tower::ServiceExt as _;
use uuid::Uuid;

pub(crate) type TestResult = Result<(), Box<dyn std::error::Error>>;

pub(crate) const PROVISIONING_TOKEN: &str = "prov-token";

pub(crate) fn make_http_client() -> Result<reqwest::Client, Box<dyn std::error::Error>> {
    Ok(ServiceClient::build_http_client()?)
}

pub(crate) fn make_service_client(
    timeout: Duration,
) -> Result<ServiceClient, Box<dyn std::error::Error>> {
    Ok(ServiceClient::new(
        make_http_client()?,
        PROVISIONING_TOKEN.to_owned(),
        timeout,
    ))
}

#[derive(Debug, Default)]
pub(crate) struct MockIdentityPort {
    tokens: HashMap<String, Identity>,
    fail_503: AtomicBool,
}

impl MockIdentityPort {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn with_user(mut self, token: &str, user_id: Uuid, permissions: &[&str]) -> Self {
        self.tokens.insert(
            token.to_owned(),
            Identity {
                user_id: user_id.to_string(),
                username: format!("user-{user_id}"),
                session_id: format!("sess-{user_id}"),
                roles: Vec::new(),
                permissions: permissions.iter().map(|perm| (*perm).to_owned()).collect(),
            },
        );
        self
    }

    pub(crate) fn with_identity(mut self, token: &str, identity: Identity) -> Self {
        self.tokens.insert(token.to_owned(), identity);
        self
    }

    pub(crate) fn set_fail_503(&self, fail: bool) {
        self.fail_503.store(fail, Ordering::SeqCst);
    }
}

#[async_trait]
impl IdentityPort for MockIdentityPort {
    async fn resolve(&self, access_token: &str) -> Result<Option<Identity>, AppError> {
        if self.fail_503.load(Ordering::SeqCst) {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        Ok(self.tokens.get(access_token).cloned())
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

pub(crate) fn build_wiremock_state(
    pool: PgPool,
    identity_uri: &str,
    academic_uri: &str,
    student_uri: &str,
    employee_uri: &str,
    presence_uri: &str,
    identity: Arc<dyn IdentityPort>,
) -> Result<AssessmentState, Box<dyn std::error::Error>> {
    let http = make_http_client()?;
    let timeout = Duration::from_secs(3);
    let client = ServiceClient::new(http.clone(), PROVISIONING_TOKEN.to_owned(), timeout);
    Ok(AssessmentState {
        pool,
        tz: jakarta_tz(),
        provisioning_token: PROVISIONING_TOKEN.to_owned(),
        bulk_request_timeout: Duration::from_secs(60),
        identity,
        audit_log: Arc::new(HttpAuditLogClient::new(
            http,
            identity_uri,
            PROVISIONING_TOKEN.to_owned(),
            timeout,
        )),
        academic: Arc::new(HttpAcademicLookup::new(
            client.clone(),
            academic_uri.to_owned(),
        )),
        enrollments: Arc::new(HttpEnrollmentLookup::new(
            client.clone(),
            student_uri.to_owned(),
        )),
        students: Arc::new(HttpStudentIdentity::new(
            client.clone(),
            student_uri.to_owned(),
        )),
        employee: Arc::new(HttpEmployeeLookup::new(
            client.clone(),
            employee_uri.to_owned(),
        )),
        profiles: Arc::new(HttpProfileLookup::with_max_entries(
            client.clone(),
            identity_uri.to_owned(),
            Duration::ZERO,
            0,
        )),
        presence: Arc::new(HttpPresenceLookup::new(client, presence_uri.to_owned())),
        rdm_config: RdmPushConfig::default(),
        rdm_gateway: Arc::new(UnconfiguredRdmGateway),
        rdm_push_lock: Arc::new(SingleFlightPushLock::new()),
    })
}

pub(crate) fn build_single_server_state(
    pool: PgPool,
    mock_uri: &str,
    identity: Arc<dyn IdentityPort>,
) -> Result<AssessmentState, Box<dyn std::error::Error>> {
    build_wiremock_state(
        pool, mock_uri, mock_uri, mock_uri, mock_uri, mock_uri, identity,
    )
}

pub(crate) fn json_request(
    method: Method,
    uri: &str,
    bearer: Option<&str>,
    prov: Option<&str>,
    body: Option<Value>,
) -> Result<Request<Body>, Box<dyn std::error::Error>> {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(tok) = bearer {
        req = req.header("authorization", format!("Bearer {tok}"));
    }
    if let Some(token) = prov {
        req = req.header("x-provisioning-token", token);
    }
    let payload = if let Some(val) = body {
        req = req.header("content-type", "application/json");
        Body::from(serde_json::to_vec(&val)?)
    } else {
        Body::empty()
    };
    Ok(req.body(payload)?)
}

pub(crate) async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    bearer: Option<&str>,
    prov: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let request = json_request(method, uri, bearer, prov, body)?;
    let resp = app.clone().oneshot(request).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await?;
    let parsed: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, parsed))
}

const SAFE_METADATA: [&str; 13] = [
    "alreadyPublished",
    "classroomId",
    "count",
    "enrollmentIds",
    "fields",
    "published",
    "semesterId",
    "studentIds",
    "subjectId",
    "teachingAssignmentId",
    "total",
    "unpublished",
    "withoutScores",
];

pub(crate) async fn recorded_actions(
    server: &wiremock::MockServer,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut actions = Vec::new();
    for request in server.received_requests().await.unwrap_or_default() {
        if request.url.path() != "/audit-logs" {
            continue;
        }
        let record: Value = serde_json::from_slice(&request.body)?;
        assert!(record["userId"].is_string(), "{record}");
        let from_change_history = record["metadata"]["path"].is_string();
        if from_change_history {
            continue;
        }
        for name in record["metadata"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(name, _)| name)
        {
            assert!(SAFE_METADATA.contains(&name.as_str()), "{record}");
        }
        actions.push(record["action"].as_str().ok_or("action")?.to_owned());
    }
    Ok(actions)
}
