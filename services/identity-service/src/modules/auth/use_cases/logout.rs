use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::auth::repo::commands;

pub async fn revoke_session_family_by_id(pool: &PgPool, session_id: Uuid) -> Result<(), AppError> {
    commands::revoke_session_family(pool, session_id).await
}
