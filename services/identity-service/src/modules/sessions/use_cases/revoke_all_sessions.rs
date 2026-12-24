use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::auth::repo::session_repo::revoke_user_sessions;
use crate::modules::sessions::repo;

pub async fn execute(pool: &PgPool, user_id: Uuid) -> Result<(), AppError> {
    if !repo::user_exists(pool, user_id).await? {
        return Err(AppError::not_found("USER_NOT_FOUND"));
    }
    revoke_user_sessions(pool, user_id).await
}
