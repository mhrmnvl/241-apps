use std::fmt::Display;

use async_trait::async_trait;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry, audit};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::audit_logs::domain::{AuditLogEntryResponseDto, IngestAuditLogDto};
use crate::modules::audit_logs::repo;
use crate::state::IdentityState;

pub async fn record_audit_log<'c>(
    pool: impl sqlx::PgExecutor<'c>,
    dto: &IngestAuditLogDto,
) -> Result<AuditLogEntryResponseDto, AppError> {
    if dto.action.trim().is_empty() || dto.resource.trim().is_empty() {
        return Err(AppError::bad_request("INVALID_AUDIT_ENTRY"));
    }
    if dto.action.len() > 100 || dto.resource.len() > 100 {
        return Err(AppError::bad_request("INVALID_AUDIT_ENTRY"));
    }
    repo::insert_audit_log(pool, dto).await
}

pub struct LocalAuditLog<'a>(pub &'a PgPool);

#[async_trait]
impl AuditLogClient for LocalAuditLog<'_> {
    async fn create(&self, entry: AuditLogEntry) -> Result<(), AppError> {
        let parse = |id: Option<String>| id.and_then(|id| Uuid::parse_str(&id).ok());
        let dto = IngestAuditLogDto {
            user_id: parse(entry.user_id),
            action: entry.action,
            resource: entry.resource,
            resource_id: parse(entry.resource_id),
            metadata: entry.metadata,
            ip_address: entry.ip_address,
            user_agent: entry.user_agent,
        };
        record_audit_log(self.0, &dto).await.map(|_| ())
    }
}

pub async fn audit_change(
    state: &IdentityState,
    user: AuthenticatedUser,
    action: &str,
    id: impl Display,
    metadata: Option<Value>,
) {
    let (client, actor) = (LocalAuditLog(&state.pool), Some(user.user_id));
    audit(&client, actor, action, Some(id.to_string()), metadata).await;
}
