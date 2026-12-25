use std::sync::Arc;
use std::time::Duration;

use jiff::tz::TimeZone;
use platform_core::audit_log::{AuditLogClient, HttpAuditLogClient};
use platform_core::auth::HasIdentityPort;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig, IdentityPort};
use platform_core::service_client::ServiceClient;
use platform_core::storage::{HttpS3Storage, ObjectStoragePort};
use serde_json::Value;
use sqlx::PgPool;
use tokio::sync::Semaphore;
use uuid::Uuid;

use crate::config::ExamConfig;
use crate::platform::academic::{AcademicLookupPort, HttpAcademicLookup};
use crate::platform::assessment::{HttpScorePublisher, ScorePublisherPort};
use crate::platform::employee::{EmployeeLookupPort, HttpEmployeeLookup};
use crate::platform::identity::{HttpIdentityDirectory, IdentityDirectoryPort};
use crate::platform::student::{HttpStudentLookup, StudentLookupPort};
use platform_core::cache::TtlCache;

pub const MY_EXAMS_CACHE_TTL: Duration = Duration::from_secs(5);
pub const MY_EXAMS_CACHE_MAX_ENTRIES: usize = 2_000;

#[derive(Clone)]
pub struct ExamState {
    pub pool: PgPool,
    pub tz: TimeZone,
    pub access_code_secret: String,
    pub allowed_origins: Vec<String>,
    pub bulk_request_timeout: Duration,
    pub identity: Arc<dyn IdentityPort>,
    pub audit_log: Arc<dyn AuditLogClient>,
    pub storage: Arc<dyn ObjectStoragePort>,
    pub academic: Arc<dyn AcademicLookupPort>,
    pub employee: Arc<dyn EmployeeLookupPort>,
    pub student: Arc<dyn StudentLookupPort>,
    pub identity_directory: Arc<dyn IdentityDirectoryPort>,
    pub score_publisher: Arc<dyn ScorePublisherPort>,
    pub my_exams_cache: Arc<TtlCache<Uuid, Value>>,
    pub excel_parse_semaphore: Arc<Semaphore>,
}

fn identity_client(cfg: &ExamConfig, http: reqwest::Client) -> Arc<dyn IdentityPort> {
    let cache = IdentityCacheConfig {
        ttl: cfg.platform.identity_cache_ttl,
        timeout: cfg.platform.identity_timeout,
        max_entries: cfg.platform.identity_cache_max_entries,
        max_concurrent: cfg.platform.identity_max_concurrent,
    };
    Arc::new(HttpIdentityClient::new(
        http,
        &cfg.platform.identity_service_url,
        cfg.platform.provisioning_service_token.clone(),
        cache,
    ))
}

fn audit_client(cfg: &ExamConfig, http: reqwest::Client) -> Arc<dyn AuditLogClient> {
    Arc::new(HttpAuditLogClient::new(
        http,
        &cfg.platform.identity_service_url,
        cfg.platform.provisioning_service_token.clone(),
        cfg.platform.identity_timeout,
    ))
}

impl ExamState {
    pub fn from_config(cfg: &ExamConfig, pool: PgPool) -> Result<Self, reqwest::Error> {
        let http = ServiceClient::build_http_client()?;
        let token = cfg.platform.provisioning_service_token.clone();
        let id_url = cfg.platform.identity_service_url.clone();
        let client = ServiceClient::new(http.clone(), token.clone(), cfg.upstream_timeout);
        Ok(Self {
            pool,
            tz: cfg.platform.school_time_zone.clone(),
            access_code_secret: cfg.access_code_secret.clone(),
            allowed_origins: cfg.allowed_origins.clone(),
            bulk_request_timeout: cfg.bulk_request_timeout,
            identity: identity_client(cfg, http.clone()),
            audit_log: audit_client(cfg, http.clone()),
            storage: Arc::new(HttpS3Storage::new(
                http.clone(),
                cfg.s3.clone(),
                cfg.upstream_timeout,
            )),
            academic: Arc::new(HttpAcademicLookup::new(
                client.clone(),
                cfg.academic_service_url.clone(),
            )),
            employee: Arc::new(HttpEmployeeLookup::new(
                client.clone(),
                cfg.employee_service_url.clone(),
            )),
            student: Arc::new(HttpStudentLookup::new(
                client.clone(),
                cfg.student_service_url.clone(),
            )),
            identity_directory: Arc::new(HttpIdentityDirectory::new(client, id_url)),
            score_publisher: Arc::new(HttpScorePublisher::new(
                http,
                &cfg.assessment_service_url,
                token,
                cfg.upstream_timeout,
            )),
            my_exams_cache: Arc::new(TtlCache::new(
                MY_EXAMS_CACHE_TTL,
                MY_EXAMS_CACHE_MAX_ENTRIES,
            )),
            excel_parse_semaphore: Arc::new(Semaphore::new(1)),
        })
    }
}

impl HasIdentityPort for ExamState {
    fn identity_port(&self) -> Arc<dyn IdentityPort> {
        Arc::clone(&self.identity)
    }
}
