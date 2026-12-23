use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::catalog;
use crate::modules::roles::domain::RoleWithPermissionsResponseDto;
use crate::modules::roles::repo::queries;

pub async fn execute(
    pool: &PgPool,
    role_id: Uuid,
    caller_id: Uuid,
) -> Result<RoleWithPermissionsResponseDto, AppError> {
    let role = queries::find_role_with_permissions(pool, role_id)
        .await?
        .ok_or_else(|| AppError::not_found("Role tidak ditemukan"))?;
    if role.code == catalog::break_glass_role_code()
        && !queries::is_user_break_glass(pool, caller_id).await?
    {
        return Err(AppError::not_found("Role tidak ditemukan"));
    }
    Ok(role)
}
