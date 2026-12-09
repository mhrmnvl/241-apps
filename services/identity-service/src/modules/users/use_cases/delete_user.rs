use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::users::repo;

pub async fn execute(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    if !repo::soft_delete_user(pool, id).await? {
        return Err(AppError::not_found("User not found"));
    }
    Ok(())
}
