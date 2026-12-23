use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::sessions::repo;

pub async fn execute(pool: &PgPool, user_id: Uuid) -> Result<(), AppError> {
    if !repo::user_exists(pool, user_id).await? {
        return Err(AppError::not_found("Pengguna tidak ditemukan"));
    }
    repo::revoke_all_for_user(pool, user_id).await
}
