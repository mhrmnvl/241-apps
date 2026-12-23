use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::permissions::repo;

pub async fn execute(pool: &PgPool, role_id: Uuid, permission_id: Uuid) -> Result<(), AppError> {
    if !repo::role_exists(pool, role_id).await? {
        return Err(AppError::not_found("Role tidak ditemukan"));
    }
    if !repo::permission_exists(pool, permission_id).await? {
        return Err(AppError::not_found("Permission tidak ditemukan"));
    }
    repo::assign_to_role(pool, role_id, permission_id).await
}
