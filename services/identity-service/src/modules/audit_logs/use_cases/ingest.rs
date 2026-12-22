use platform_core::error::AppError;

use crate::modules::audit_logs::domain::{AuditLogEntryResponseDto, IngestAuditLogDto};
use crate::modules::audit_logs::repo;

pub async fn record_audit_log<'c>(
    pool: impl sqlx::PgExecutor<'c>,
    dto: &IngestAuditLogDto,
) -> Result<AuditLogEntryResponseDto, AppError> {
    if dto.action.trim().is_empty() || dto.resource.trim().is_empty() {
        return Err(AppError::bad_request("action dan resource wajib diisi"));
    }
    if dto.action.len() > 100 || dto.resource.len() > 100 {
        return Err(AppError::bad_request("action/resource terlalu panjang"));
    }
    repo::insert_audit_log(pool, dto).await
}
