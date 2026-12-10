use std::sync::Arc;
use std::time::Duration;

use platform_core::auth::HasIdentityPort;
use platform_core::identity::IdentityPort;
use platform_core::provisioning::HasProvisioningToken;
use platform_core::storage::{HttpS3Storage, ObjectStoragePort};
use sqlx::PgPool;

use crate::config::{IdentityConfig, S3PresignConfig};
use crate::platform::google_oauth::{GoogleOAuthPort, HttpGoogleOAuthClient};
use crate::platform::resend_email::{EmailSenderPort, ResendEmailClient};
use crate::shared::identity_port::LocalIdentityPort;
use crate::shared::jwt::JwtManager;
use crate::shared::password::PasswordHasher;
use crate::shared::rate_limit::RateLimiter;
use crate::shared::same_origin::SameOriginChecker;

#[derive(Clone)]
pub struct IdentityState {
    pub pool: PgPool,
    pub config: Arc<IdentityConfig>,
    pub jwt: JwtManager,
    pub password: PasswordHasher,
    pub same_origin: SameOriginChecker,
    pub rate_limiter: RateLimiter,
    pub storage: Option<Arc<dyn ObjectStoragePort>>,
    pub s3_presign: Option<S3PresignConfig>,
    pub google_oauth: Option<Arc<dyn GoogleOAuthPort>>,
    pub email_sender: Arc<dyn EmailSenderPort>,
    pub identity_port: Arc<dyn IdentityPort>,
}

impl IdentityState {
    pub fn from_config(pool: PgPool, config: IdentityConfig, http: reqwest::Client) -> Self {
        let is_prod = config.is_production();
        let jwt = JwtManager::new(
            config.jwt_secret.clone(),
            config.jwt_access_ttl,
            config.jwt_refresh_ttl,
            Duration::from_hours(config.sso_absolute_session_days.saturating_mul(24)),
        );
        let (storage, google_oauth, email_sender) = build_adapters(&config, http, is_prod);
        let identity_port: Arc<dyn IdentityPort> =
            Arc::new(LocalIdentityPort::new(pool.clone(), jwt.clone()));
        let s3_presign = config.s3_presign.clone();
        Self {
            pool,
            password: PasswordHasher::new(config.password_hash_concurrency),
            same_origin: SameOriginChecker::new(
                is_prod,
                config.frontend_urls.clone(),
                config.sso_accounts_origin.clone(),
                config.sso_app_origins(),
            ),
            rate_limiter: RateLimiter::new(
                config.throttle_ttl,
                config.throttle_limit,
                config.auth_throttle_ttl,
                config.auth_throttle_limit,
                config.trust_proxy,
            ),
            config: Arc::new(config),
            jwt,
            storage,
            s3_presign,
            google_oauth,
            email_sender,
            identity_port,
        }
    }

    #[must_use]
    pub fn with_google_oauth(mut self, client: Option<Arc<dyn GoogleOAuthPort>>) -> Self {
        self.google_oauth = client;
        self
    }

    #[must_use]
    pub fn with_email_sender(mut self, sender: Arc<dyn EmailSenderPort>) -> Self {
        self.email_sender = sender;
        self
    }

    #[must_use]
    pub fn with_storage(
        mut self,
        storage: Option<Arc<dyn ObjectStoragePort>>,
        presign: Option<S3PresignConfig>,
    ) -> Self {
        self.storage = storage;
        self.s3_presign = presign;
        self
    }
}

impl HasIdentityPort for IdentityState {
    fn identity_port(&self) -> Arc<dyn IdentityPort> {
        Arc::clone(&self.identity_port)
    }
}

impl HasProvisioningToken for IdentityState {
    fn provisioning_token(&self) -> &str {
        &self.config.provisioning_service_token
    }
}

type AdapterTuple = (
    Option<Arc<dyn ObjectStoragePort>>,
    Option<Arc<dyn GoogleOAuthPort>>,
    Arc<dyn EmailSenderPort>,
);

fn build_adapters(config: &IdentityConfig, http: reqwest::Client, is_prod: bool) -> AdapterTuple {
    let storage = config.storage.clone().map(|s3_cfg| {
        let client: Arc<dyn ObjectStoragePort> = Arc::new(HttpS3Storage::new(
            http.clone(),
            s3_cfg,
            Duration::from_secs(15),
        ));
        client
    });
    let google_oauth = config.google_oauth.clone().map(|g_cfg| {
        let client: Arc<dyn GoogleOAuthPort> =
            Arc::new(HttpGoogleOAuthClient::new(http.clone(), g_cfg));
        client
    });
    let email_sender: Arc<dyn EmailSenderPort> = Arc::new(ResendEmailClient::new(
        http,
        config.resend.api_key.clone(),
        config.resend.from_email.clone(),
        is_prod,
    ));
    (storage, google_oauth, email_sender)
}
