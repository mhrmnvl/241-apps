use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::roles::domain::RoleWithPermissionsResponseDto;
use crate::modules::roles::repo::queries;

pub async fn execute(
    pool: &PgPool,
    caller_id: Uuid,
) -> Result<Vec<RoleWithPermissionsResponseDto>, AppError> {
    let is_bg = queries::is_user_break_glass(pool, caller_id).await?;
    queries::list_roles(pool, is_bg).await
}
