use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Default)]
pub(crate) struct RecordedAudit {
    pub entries: RwLock<Vec<AuditLogEntry>>,
}

#[async_trait]
impl AuditLogClient for RecordedAudit {
    async fn create(&self, entry: AuditLogEntry) -> Result<(), AppError> {
        self.entries.write().await.push(entry);
        Ok(())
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
