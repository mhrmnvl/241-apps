use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::audit_logs::domain::AuditLogStatsResponseDto;
use crate::modules::audit_logs::repo;

pub async fn execute(pool: &PgPool) -> Result<AuditLogStatsResponseDto, AppError> {
    repo::get_stats(pool).await
}
