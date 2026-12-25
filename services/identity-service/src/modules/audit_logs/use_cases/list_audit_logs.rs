use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::audit_logs::domain::{AuditLogEntryResponseDto, ListAuditLogsQuery};
use crate::modules::audit_logs::repo;

pub async fn execute(
    pool: &PgPool,
    query: &ListAuditLogsQuery,
) -> Result<(Vec<AuditLogEntryResponseDto>, i64), AppError> {
    let paging = query.pagination().validated()?;
    repo::list_audit_logs(pool, query, paging.limit, paging.offset).await
}
