use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::sessions::domain::AuthSessionResponseDto;
use crate::modules::sessions::repo;

pub async fn execute(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<AuthSessionResponseDto>, AppError> {
    if !repo::user_exists(pool, user_id).await? {
        return Err(AppError::not_found("Pengguna tidak ditemukan"));
    }
    repo::list_active_for_user(pool, user_id).await
}
