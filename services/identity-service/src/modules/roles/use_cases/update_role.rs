use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::catalog;
use crate::modules::roles::domain::{
    RoleWithPermissionsResponseDto, UpdateRoleDto, validate_role_name,
};
use crate::modules::roles::repo::{commands, queries};

pub async fn execute(
    pool: &PgPool,
    role_id: Uuid,
    dto: &UpdateRoleDto,
) -> Result<RoleWithPermissionsResponseDto, AppError> {
    let role = queries::find_role_row(pool, role_id)
        .await?
        .ok_or_else(|| AppError::not_found("Role tidak ditemukan"))?;
    if role.code == catalog::break_glass_role_code() {
        return Err(AppError::forbidden(format!(
            "Role {} adalah role sistem sehingga tidak dapat diubah",
            role.code
        )));
    }
    let name = match dto.name.as_deref() {
        Some(raw) => Some(validate_role_name(raw)?),
        None => None,
    };
    commands::update_role(
        pool,
        role_id,
        name.as_deref(),
        &dto.description,
        dto.permission_ids.as_deref(),
    )
    .await?;
    queries::find_role_with_permissions(pool, role_id)
        .await?
        .ok_or_else(|| AppError::not_found("Role tidak ditemukan"))
}
