use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use axum::Router;
use inventory_service::app::build_router;
use inventory_service::state::InventoryState;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::time::jakarta_tz;
use sqlx::PgPool;
use tokio::sync::Mutex;
use uuid::Uuid;

pub(crate) struct FakeIdentity {
    user_id: Uuid,
    permissions: Vec<String>,
}

#[async_trait]
impl IdentityPort for FakeIdentity {
    async fn resolve(&self, access_token: &str) -> Result<Option<Identity>, AppError> {
        if access_token != "valid-token" {
            return Ok(None);
        }
        Ok(Some(Identity {
            user_id: self.user_id.to_string(),
            username: "tester@mts241".to_owned(),
            session_id: "sess-1".to_owned(),
            roles: vec![],
            permissions: self.permissions.clone(),
        }))
    }

    async fn names(&self, user_ids: &[Uuid]) -> HashMap<Uuid, String> {
        user_ids
            .iter()
            .map(|id| (*id, format!("Staff {id}")))
            .collect()
    }
}

#[derive(Default)]
pub(crate) struct FakeAuditLog {
    pub entries: Mutex<Vec<AuditLogEntry>>,
}

#[async_trait]
impl AuditLogClient for FakeAuditLog {
    async fn create(&self, entry: AuditLogEntry) -> Result<(), AppError> {
        self.entries.lock().await.push(entry);
        Ok(())
    }
}

pub(crate) fn make_app(pool: PgPool, permissions: &[&str]) -> (Router, Arc<FakeAuditLog>, Uuid) {
    let user_id = Uuid::new_v4();
    let audit = Arc::new(FakeAuditLog::default());
    let state = InventoryState {
        pool,
        tz: jakarta_tz(),
        identity: Arc::new(FakeIdentity {
            user_id,
            permissions: permissions.iter().map(|s| (*s).to_owned()).collect(),
        }),
        audit_log: audit.clone(),
    };
    (build_router(state), audit, user_id)
}
