use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::auth::use_cases::logout::revoke_session_family_by_id;
use crate::modules::sessions::repo;

pub async fn execute(pool: &PgPool, session_id: Uuid) -> Result<(), AppError> {
    if !repo::session_exists(pool, session_id).await? {
        return Err(AppError::not_found("Sesi tidak ditemukan"));
    }
    revoke_session_family_by_id(pool, session_id).await
}
