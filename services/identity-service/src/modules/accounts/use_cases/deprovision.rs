use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::accounts::repo::commands;

pub async fn execute(pool: &PgPool, user_id: Uuid) -> Result<(), AppError> {
    if !commands::soft_delete_account(pool, user_id).await? {
        return Err(AppError::not_found("Akun tidak ditemukan"));
    }
    Ok(())
}
