use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::users::repo;

pub async fn execute(pool: &PgPool, caller_id: Uuid, id: Uuid) -> Result<(), AppError> {
    if repo::is_user_break_glass(pool, id).await?
        && !repo::is_user_break_glass(pool, caller_id).await?
    {
        return Err(AppError::forbidden("Akun darurat tidak dapat dihapus"));
    }
    if !repo::soft_delete_user(pool, id).await? {
        return Err(AppError::not_found("Pengguna tidak ditemukan"));
    }
    Ok(())
}
