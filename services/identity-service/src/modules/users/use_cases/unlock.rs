use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::{auth::lockout, users::repo};

pub async fn execute(pool: &PgPool, caller: Uuid, id: Uuid) -> Result<(), AppError> {
    if repo::is_user_break_glass(pool, id).await?
        && !repo::is_user_break_glass(pool, caller).await?
    {
        return Err(AppError::forbidden(
            "Break-glass account cannot be modified",
        ));
    }
    super::get_user::execute(pool, id).await?;
    let mut tx = pool.begin().await?;
    lockout::unlock(&mut tx, id, Some(caller)).await?;
    tx.commit().await?;
    Ok(())
}
