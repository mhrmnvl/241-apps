use std::fmt::Display;

use async_trait::async_trait;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry, audit};
use platform_core::auth::AuthenticatedUser;
use platform_core::change_log::mark_change_recorded;
use platform_core::error::AppError;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::audit_logs::domain::{AuditLogEntryResponseDto, IngestAuditLogDto};
use crate::modules::audit_logs::repo;
use crate::state::IdentityState;

pub(crate) struct LocalAuditLog {
    pool: PgPool,
}

impl LocalAuditLog {
    #[must_use]
    pub(crate) const fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AuditLogClient for LocalAuditLog {
    async fn create(&self, entry: AuditLogEntry) -> Result<(), AppError> {
        let as_uuid = |id: Option<String>| id.and_then(|value| Uuid::parse_str(&value).ok());
        let dto = IngestAuditLogDto {
            user_id: as_uuid(entry.user_id),
            action: entry.action,
            resource: entry.resource,
            resource_id: as_uuid(entry.resource_id),
            metadata: entry.metadata,
            ip_address: entry.ip_address,
            user_agent: entry.user_agent,
        };
        record_audit_log(&self.pool, &dto).await.map(|_| ())
    }
}

pub async fn record_audit_log<'c>(
    pool: impl sqlx::PgExecutor<'c>,
    dto: &IngestAuditLogDto,
) -> Result<AuditLogEntryResponseDto, AppError> {
    mark_change_recorded();
    if dto.action.trim().is_empty() || dto.resource.trim().is_empty() {
        return Err(AppError::bad_request("INVALID_AUDIT_ENTRY"));
    }
    if dto.action.len() > 100 || dto.resource.len() > 100 {
        return Err(AppError::bad_request("INVALID_AUDIT_ENTRY"));
    }
    repo::insert_audit_log(pool, dto).await
}

pub async fn audit_change(
    state: &IdentityState,
    user: AuthenticatedUser,
    action: &str,
    id: impl Display,
    metadata: Option<Value>,
) {
    let (client, actor) = (LocalAuditLog::new(state.pool.clone()), Some(user.user_id));
    audit(&client, actor, action, Some(id.to_string()), metadata).await;
}
