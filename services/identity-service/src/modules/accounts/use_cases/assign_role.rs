use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::accounts::repo::{commands, queries};

pub async fn execute(pool: &PgPool, user_id: Uuid, role_code: &str) -> Result<(), AppError> {
    if !queries::user_exists(pool, user_id).await? {
        return Err(AppError::not_found("Akun tidak ditemukan"));
    }
    commands::assign_role_idempotent(pool, user_id, role_code.trim()).await
}
