use std::sync::Arc;

use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use platform_core::audit_log::AuditLogClient;
use platform_core::auth::HasIdentityPort;
use platform_core::error::AppError;
use platform_core::identity::IdentityPort;
use platform_core::storage::ObjectStoragePort;
use sqlx::PgPool;

use crate::config::PortalConfig;
use crate::platform::profile_lookup::ProfileLookupPort;
use crate::platform::school_snapshot::SchoolSnapshotPort;
use crate::shared::public_cache::PublicCache;
use crate::shared::s3_presign::presign_get_url;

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

    pub fn presign_get(&self, key: &str, now: DateTime<Utc>) -> Result<String, AppError> {
        presign_get_url(
            &self.public_endpoint,
            &self.region,
            &self.bucket,
            &self.access_key_id,
            &self.secret_access_key,
            key,
            self.signed_url_expiry_secs,
            now,
        )
    }
}

#[derive(Clone)]
pub struct PortalState {
    pub pool: PgPool,
    pub tz: Tz,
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
