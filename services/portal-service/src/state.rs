use std::sync::Arc;
use std::time::Duration;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use platform_core::audit_log::{AuditLogClient, HttpAuditLogClient};
use platform_core::auth::HasIdentityPort;
use platform_core::config::PlatformConfig;
use platform_core::db::create_pool;
use platform_core::error::AppError;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig, IdentityPort};
use platform_core::service_client::ServiceClient;
use platform_core::storage::{HttpS3Storage, ObjectStoragePort};
use sqlx::PgPool;

use crate::config::PortalConfig;
use crate::platform::profile_lookup::{HttpProfileLookup, ProfileLookupPort};
use crate::platform::school_snapshot::{HttpSchoolSnapshot, SchoolSnapshotPort};
use crate::shared::public_cache::{DEFAULT_PUBLIC_CACHE_MAX_ENTRIES, PublicCache};
use platform_core::storage::{S3StorageConfig, presign_get};

#[derive(Debug, Clone)]
pub struct S3PresignConfig {
    pub public_endpoint: String,
    pub region: String,
    pub bucket: String,
    pub access_key_id: String,
    pub secret_access_key: String,
    pub signed_url_expiry_secs: u64,
}

impl S3PresignConfig {
    pub fn from_portal_config(cfg: &PortalConfig) -> Self {
        Self {
            public_endpoint: cfg.s3_public_endpoint.clone(),
            region: cfg.storage.region.clone(),
            bucket: cfg.storage.bucket.clone(),
            access_key_id: cfg.storage.access_key_id.clone(),
            secret_access_key: cfg.storage.secret_access_key.clone(),
            signed_url_expiry_secs: cfg.s3_signed_url_expiry_secs,
        }
    }

    pub fn presign_get(&self, key: &str, now: Timestamp) -> Result<String, AppError> {
        let storage = S3StorageConfig {
            endpoint: self.public_endpoint.clone(),
            region: self.region.clone(),
            bucket: self.bucket.clone(),
            access_key_id: self.access_key_id.clone(),
            secret_access_key: self.secret_access_key.clone(),
        };
        let expires = Duration::from_secs(self.signed_url_expiry_secs);
        presign_get(&storage, key, expires, now)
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
    pub profile_lookup: Arc<dyn ProfileLookupPort>,
    pub school_snapshot: Arc<dyn SchoolSnapshotPort>,
    pub public_cache: PublicCache,
    pub portal_base_url: String,
    pub portal_dist_path: String,
    pub cache_html: bool,
}

impl HasIdentityPort for PortalState {
    fn identity_port(&self) -> Arc<dyn IdentityPort> {
        Arc::clone(&self.identity)
    }
}

fn identity_cache_config(platform: &PlatformConfig) -> IdentityCacheConfig {
    IdentityCacheConfig {
        ttl: platform.identity_cache_ttl,
        timeout: platform.identity_timeout,
        max_entries: platform.identity_cache_max_entries,
        max_concurrent: platform.identity_max_concurrent,
    }
}

fn build_snapshot_port(
    cfg: &PortalConfig,
    http: &reqwest::Client,
    profile_lookup: &Arc<dyn ProfileLookupPort>,
) -> Arc<dyn SchoolSnapshotPort> {
    let client = ServiceClient::new(
        http.clone(),
        cfg.platform.provisioning_service_token.clone(),
        cfg.school_snapshot_timeout,
    );
    Arc::new(HttpSchoolSnapshot::new(
        client,
        cfg.platform.identity_service_url.clone(),
        cfg.academic_service_url.clone(),
        cfg.hr_service_url.clone(),
        cfg.student_service_url.clone(),
        Arc::clone(profile_lookup),
        cfg.school_snapshot_cache_ttl,
    ))
}

impl PortalState {
    pub async fn from_config(cfg: PortalConfig) -> Result<Self, Box<dyn std::error::Error>> {
        let pool = create_pool(&cfg.platform.db).await?;
        let http = ServiceClient::build_http_client()?;
        let token = cfg.platform.provisioning_service_token.clone();
        let id_url = cfg.platform.identity_service_url.clone();
        let profile_client =
            ServiceClient::new(http.clone(), token.clone(), cfg.platform.identity_timeout);
        let profile_lookup: Arc<dyn ProfileLookupPort> = Arc::new(HttpProfileLookup::new(
            profile_client,
            id_url.clone(),
            cfg.profile_lookup_cache_ttl,
            cfg.profile_lookup_cache_max_entries,
        ));
        let school_snapshot = build_snapshot_port(&cfg, &http, &profile_lookup);
        let s3_presign_cfg = S3PresignConfig::from_portal_config(&cfg);

        Ok(Self {
            pool,
            tz: cfg.platform.school_time_zone.clone(),
            identity: Arc::new(HttpIdentityClient::new(
                http.clone(),
                &id_url,
                token.clone(),
                identity_cache_config(&cfg.platform),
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
            public_cache: PublicCache::new(
                cfg.portal_public_cache_ttl,
                DEFAULT_PUBLIC_CACHE_MAX_ENTRIES,
            ),
            portal_base_url: cfg.portal_base_url,
            portal_dist_path: cfg.portal_dist_path,
            cache_html: cfg.portal_cache_html,
        })
    }
}
