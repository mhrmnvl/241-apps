use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::permissions::domain::{
    PermissionItemResponseDto, UpdatePermissionDto, validate_description,
};
use crate::modules::permissions::repo;

pub async fn execute(
    pool: &PgPool,
    id: Uuid,
    dto: &UpdatePermissionDto,
) -> Result<PermissionItemResponseDto, AppError> {
    let normalized = match &dto.description {
        PatchField::Unchanged => PatchField::Unchanged,
        PatchField::Clear => PatchField::Clear,
        PatchField::Set(v) => match validate_description(Some(v))? {
            Some(clean) => PatchField::Set(clean),
            None => PatchField::Clear,
        },
    };
    repo::update_permission(pool, id, &normalized)
        .await?
        .ok_or_else(|| AppError::not_found("Permission tidak ditemukan"))
}
