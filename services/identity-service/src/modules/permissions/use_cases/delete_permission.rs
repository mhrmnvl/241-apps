use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::permissions::repo;

pub async fn execute(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    if !repo::delete_permission(pool, id).await? {
        return Err(AppError::not_found("Permission tidak ditemukan"));
    }
    Ok(())
}
