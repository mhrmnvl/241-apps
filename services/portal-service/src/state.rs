use std::sync::Arc;
use std::time::Duration;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use service_clients::admission::AdmissionClient;
use service_clients::employee::EmployeeClient;
use service_clients::library::LibraryClient;
use service_kit::audit_log::{AuditLogClient, HttpAuditLogClient};
use service_kit::auth::HasIdentityPort;
use service_kit::db::create_pool;
use service_kit::error::AppError;
use service_kit::identity::{HttpIdentityClient, IdentityCacheConfig, IdentityPort};
use service_kit::service_client::ServiceClient;
use service_kit::storage::{HttpS3Storage, ObjectStoragePort};
use sqlx::PgPool;

use crate::clients::admission_info::AdmissionInfo;
use crate::clients::employee_directory::EmployeeDirectory;
use crate::clients::library_shelf::LibraryShelf;
use crate::clients::normalize_optional_url;
use crate::clients::school_snapshot::{HttpSchoolSnapshot, SchoolSnapshotPort};
use crate::config::PortalConfig;
use crate::shared::public_cache::{DEFAULT_PUBLIC_CACHE_MAX_ENTRIES, PublicCache};
use service_kit::profiles::{NameProfile, ProfileBatchClient, ProfileLookup};
use service_kit::storage::{S3StorageConfig, presign_get, presign_get_pdf};

#[derive(Debug, Clone)]
pub struct S3PresignConfig {
    pub public_endpoint: String,
    pub region: String,
    pub bucket: String,
    pub access_key_id: String,
    pub secret_access_key: String,
    pub signed_url_ttl: Duration,
}

impl S3PresignConfig {
    pub fn from_portal_config(cfg: &PortalConfig) -> Self {
        Self {
            public_endpoint: cfg.s3_public_endpoint.clone(),
            region: cfg.storage.region.clone(),
            bucket: cfg.storage.bucket.clone(),
            access_key_id: cfg.storage.access_key_id.clone(),
            secret_access_key: cfg.storage.secret_access_key.clone(),
            signed_url_ttl: cfg.s3_signed_url_ttl,
        }
    }

    pub fn presign_file(
        &self,
        key: &str,
        mime_type: &str,
        original_name: &str,
        now: Timestamp,
    ) -> Result<String, AppError> {
        let storage = S3StorageConfig {
            endpoint: self.public_endpoint.clone(),
            region: self.region.clone(),
            bucket: self.bucket.clone(),
            access_key_id: self.access_key_id.clone(),
            secret_access_key: self.secret_access_key.clone(),
        };
        if mime_type == "application/pdf" {
            presign_get_pdf(&storage, key, original_name, self.signed_url_ttl, now)
        } else {
            presign_get(&storage, key, self.signed_url_ttl, now)
        }
    }
}

#[derive(Clone)]
pub struct PortalState {
    pub pool: PgPool,
    pub tz: TimeZone,
    pub identity: Arc<dyn IdentityPort>,
    pub audit_log: Arc<dyn AuditLogClient>,
    pub storage: Arc<dyn ObjectStoragePort>,
    pub s3_presign_cfg: S3PresignConfig,
    pub profile_lookup: Arc<dyn ProfileLookup<NameProfile>>,
    pub school_snapshot: Arc<dyn SchoolSnapshotPort>,
    pub employee_directory: Arc<EmployeeDirectory>,
    pub admission_info: Arc<AdmissionInfo>,
    pub library_shelf: Arc<LibraryShelf>,
    pub public_cache: PublicCache,
    pub portal_base_url: String,
}

impl HasIdentityPort for PortalState {
    fn identity_port(&self) -> Arc<dyn IdentityPort> {
        Arc::clone(&self.identity)
    }
}

fn snapshot_client(cfg: &PortalConfig, http: &reqwest::Client) -> ServiceClient {
    ServiceClient::new(
        http.clone(),
        cfg.platform.provisioning_service_token.clone(),
        cfg.school_snapshot_timeout,
    )
}

fn build_snapshot_port(
    cfg: &PortalConfig,
    http: &reqwest::Client,
    profile_lookup: &Arc<dyn ProfileLookup<NameProfile>>,
) -> Arc<dyn SchoolSnapshotPort> {
    Arc::new(HttpSchoolSnapshot::new(
        snapshot_client(cfg, http),
        cfg.platform.identity_service_url.clone(),
        cfg.academic_service_url.clone(),
        cfg.employee_service_url.clone(),
        cfg.student_service_url.clone(),
        Arc::clone(profile_lookup),
        cfg.school_snapshot_cache_ttl,
    ))
}

fn build_employee_directory(
    cfg: &PortalConfig,
    http: &reqwest::Client,
    profile_lookup: &Arc<dyn ProfileLookup<NameProfile>>,
) -> Arc<EmployeeDirectory> {
    let client = normalize_optional_url(cfg.employee_service_url.clone())
        .map(|url| EmployeeClient::new(snapshot_client(cfg, http), url));
    Arc::new(EmployeeDirectory::new(
        client,
        Arc::clone(profile_lookup),
        cfg.school_snapshot_cache_ttl,
    ))
}

fn build_admission_info(cfg: &PortalConfig, http: &reqwest::Client) -> Arc<AdmissionInfo> {
    let client = normalize_optional_url(cfg.admission_service_url.clone())
        .map(|url| AdmissionClient::new(snapshot_client(cfg, http), url));
    Arc::new(AdmissionInfo::new(client, cfg.school_snapshot_cache_ttl))
}

fn build_library_shelf(cfg: &PortalConfig, http: &reqwest::Client) -> Arc<LibraryShelf> {
    let client = normalize_optional_url(cfg.library_service_url.clone())
        .map(|url| LibraryClient::new(snapshot_client(cfg, http), url));
    Arc::new(LibraryShelf::new(client, cfg.school_snapshot_cache_ttl))
}

impl PortalState {
    pub async fn from_config(cfg: PortalConfig) -> Result<Self, Box<dyn std::error::Error>> {
        let pool = create_pool(&cfg.platform.db).await?;
        let http = ServiceClient::build_http_client()?;
        let token = cfg.platform.provisioning_service_token.clone();
        let id_url = cfg.platform.identity_service_url.clone();
        let profile_client =
            ServiceClient::new(http.clone(), token.clone(), cfg.platform.identity_timeout);
        let profile_lookup: Arc<dyn ProfileLookup<NameProfile>> =
            Arc::new(ProfileBatchClient::<NameProfile>::with_max_entries(
                profile_client,
                id_url.clone(),
                cfg.profile_lookup_cache_ttl,
                cfg.profile_lookup_cache_max_entries,
            ));
        let school_snapshot = build_snapshot_port(&cfg, &http, &profile_lookup);
        let employee_directory = build_employee_directory(&cfg, &http, &profile_lookup);
        let s3_presign_cfg = S3PresignConfig::from_portal_config(&cfg);

        Ok(Self {
            pool,
            admission_info: build_admission_info(&cfg, &http),
            library_shelf: build_library_shelf(&cfg, &http),
            tz: cfg.platform.school_time_zone.clone(),
            identity: Arc::new(HttpIdentityClient::new(
                http.clone(),
                &id_url,
                token.clone(),
                IdentityCacheConfig::from(&cfg.platform),
            )),
            audit_log: Arc::new(HttpAuditLogClient::new(
                http.clone(),
                &id_url,
                token,
                cfg.platform.identity_timeout,
            )),
            storage: Arc::new(HttpS3Storage::new(
                http,
                cfg.storage,
                Duration::from_secs(15),
            )),
            s3_presign_cfg,
            profile_lookup,
            school_snapshot,
            employee_directory,
            public_cache: PublicCache::new(
                cfg.portal_public_cache_ttl,
                DEFAULT_PUBLIC_CACHE_MAX_ENTRIES,
            ),
            portal_base_url: cfg.portal_base_url,
        })
    }
}
