use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::permissions::domain::{
    CreatePermissionDto, PermissionItemResponseDto, validate_description, validate_segment,
};
use crate::modules::permissions::repo;

pub async fn execute(
    pool: &PgPool,
    dto: &CreatePermissionDto,
) -> Result<PermissionItemResponseDto, AppError> {
    let module = validate_segment("module", &dto.module)?;
    let action = validate_segment("action", &dto.action)?;
    let description = validate_description(dto.description.as_deref())?;
    let code = format!("{module}.{action}");
    repo::create_permission(pool, &module, &action, &code, description.as_deref()).await
}
