use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::domain::{AuditLogEntryResponseDto, IngestAuditLogDto};

#[derive(FromRow)]
struct AuditLogRow {
    id: Uuid,
    user_id: Option<Uuid>,
    action: String,
    resource: String,
    resource_id: Option<Uuid>,
    metadata: Option<serde_json::Value>,
    ip_address: Option<String>,
    user_agent: Option<String>,
    created_at: DateTime<Utc>,
}

impl From<AuditLogRow> for AuditLogEntryResponseDto {
    fn from(r: AuditLogRow) -> Self {
        Self {
            id: r.id.to_string(),
            user_id: r.user_id.map(|u| u.to_string()),
            action: r.action,
            resource: r.resource,
            resource_id: r.resource_id.map(|u| u.to_string()),
            metadata: r.metadata,
            ip_address: r.ip_address,
            user_agent: r.user_agent,
            created_at: r.created_at,
        }
    }
}

pub async fn insert_audit_log(
    pool: &PgPool,
    dto: &IngestAuditLogDto,
) -> Result<AuditLogEntryResponseDto, AppError> {
    let row: AuditLogRow = sqlx::query_as(
        "INSERT INTO audit_logs
            (user_id, action, resource, resource_id, metadata, ip_address, user_agent)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING id, user_id, action, resource, resource_id, metadata, ip_address, user_agent, created_at",
    )
    .bind(dto.user_id)
    .bind(dto.action.trim())
    .bind(dto.resource.trim())
    .bind(dto.resource_id)
    .bind(&dto.metadata)
    .bind(dto.ip_address.as_deref())
    .bind(dto.user_agent.as_deref())
    .fetch_one(pool)
    .await?;
    Ok(row.into())
}
