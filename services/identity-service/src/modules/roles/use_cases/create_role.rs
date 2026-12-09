use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::roles::domain::{
    CreateRoleDto, RoleWithPermissionsResponseDto, validate_role_code, validate_role_name,
};
use crate::modules::roles::repo::{commands, queries};

pub async fn execute(
    pool: &PgPool,
    dto: &CreateRoleDto,
) -> Result<RoleWithPermissionsResponseDto, AppError> {
    let name = validate_role_name(&dto.name)?;
    let code = validate_role_code(&dto.code)?;
    let role_id = commands::create_role(
        pool,
        &name,
        &code,
        dto.description.as_deref(),
        dto.permission_ids.as_deref(),
    )
    .await?;
    queries::find_role_with_permissions(pool, role_id)
        .await?
        .ok_or_else(|| AppError::internal("Created role missing"))
}
