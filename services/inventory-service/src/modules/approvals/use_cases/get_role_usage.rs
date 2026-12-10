use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::approvals::domain::RoleUsageDto;
use crate::modules::approvals::repo;

pub(in crate::modules::approvals) async fn execute(
    pool: &PgPool,
) -> Result<Vec<RoleUsageDto>, AppError> {
    let mut conn = pool.acquire().await?;
    repo::workflow_repo::get_role_usage(&mut conn).await
}
