#![allow(dead_code, reason = "shared across integration tests")]

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::password::PasswordHasher;
use platform_core::service_client::ServiceClient;
use platform_core::time::jakarta_tz;
use sqlx::PgPool;
use student_service::clients::academic_lookup::HttpAcademicLookup;
use student_service::clients::account_provisioning::HttpAccountProvisioning;
use student_service::clients::profile_lookup::{HttpProfileLookup, ProfileSummary};
use student_service::clients::report_card_lookup::HttpReportCardLookup;
use student_service::state::StudentState;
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

#[derive(Debug, Clone, Default)]
pub(crate) struct MockIdentityPort {
    tokens: HashMap<String, Identity>,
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
}

#[async_trait]
impl IdentityPort for MockIdentityPort {
    async fn resolve(&self, access_token: &str) -> Result<Option<Identity>, AppError> {
        Ok(self.tokens.get(access_token).cloned())
    }
}

pub(crate) fn build_wiremock_state(
    pool: PgPool,
    identity_uri: &str,
    academic_uri: &str,
    assessment_uri: &str,
    identity: Arc<dyn IdentityPort>,
) -> Result<StudentState, Box<dyn std::error::Error>> {
    let http = make_http_client()?;
    let timeout = Duration::from_secs(3);
    let client = ServiceClient::new(http.clone(), PROVISIONING_TOKEN.to_owned(), timeout);
    Ok(StudentState {
        pool,
        tz: jakarta_tz(),
        provisioning_token: PROVISIONING_TOKEN.to_owned(),
        bulk_request_timeout: Duration::from_secs(60),
        password_hasher: PasswordHasher::new(2),
        identity,
        audit_log: Arc::new(HttpAuditLogClient::new(
            make_http_client()?,
            identity_uri,
            PROVISIONING_TOKEN.to_owned(),
            timeout,
        )),
        account_provisioning: Arc::new(HttpAccountProvisioning::new(
            ServiceClient::new(http, PROVISIONING_TOKEN.to_owned(), timeout),
            identity_uri,
        )),
        profile_lookup: Arc::new(HttpProfileLookup::with_max_entries(
            client.clone(),
            identity_uri.to_owned(),
            Duration::ZERO,
            0,
        )),
        academic_lookup: Arc::new(HttpAcademicLookup::new(
            client.clone(),
            academic_uri.to_owned(),
        )),
        report_card_lookup: Arc::new(HttpReportCardLookup::new(client, assessment_uri.to_owned())),
    })
}

pub(crate) fn build_single_server_state(
    pool: PgPool,
    mock_uri: &str,
    identity: Arc<dyn IdentityPort>,
) -> Result<StudentState, Box<dyn std::error::Error>> {
    build_wiremock_state(pool, mock_uri, mock_uri, mock_uri, identity)
}

pub(crate) fn sample_profile_summary(user_id: Uuid, name: &str) -> ProfileSummary {
    ProfileSummary {
        user_id,
        username: "241001".to_owned(),
        is_active: true,
        name: name.to_owned(),
        nik: "3204011204110001".to_owned(),
        gender: "MALE".to_owned(),
        birth_place: "Bandung".to_owned(),
        birth_date: "2011-04-12".to_owned(),
        email: None,
        phone: None,
        avatar_storage_key: None,
    }
}
