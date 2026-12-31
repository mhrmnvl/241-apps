use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn take_back_account(pool: &PgPool, user_id: Uuid) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let row: Option<(bool, bool)> = sqlx::query_as(
        "SELECT deleted_at IS NOT NULL,
                last_login_at IS NULL
                AND created_at > now() - interval '15 minutes'
                AND NOT EXISTS (SELECT 1 FROM auth_sessions a WHERE a.user_id = u.id)
         FROM users u WHERE u.id = $1 FOR UPDATE",
    )
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((deleted, unused)) = row else {
        return Ok(());
    };
    if deleted {
        return Ok(());
    }
    if !unused {
        return Err(AppError::conflict("ACCOUNT_TAKE_BACK_REFUSED"));
    }
    sqlx::query(
        "DELETE FROM addresses WHERE profile_id IN (SELECT id FROM profiles WHERE user_id = $1)",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM profiles WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
