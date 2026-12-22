use jiff::Timestamp;
use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

pub async fn deadline(pool: &PgPool, id: Uuid) -> Result<Option<Timestamp>, AppError> {
    let until: Option<jiff_sqlx::Timestamp> = sqlx::query_scalar(
        "SELECT locked_until FROM login_lockouts WHERE user_id = $1 AND locked_until IS NOT NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(until.map(jiff_sqlx::Timestamp::to_jiff))
}

pub async fn fail(
    conn: &mut PgConnection,
    id: Uuid,
    now: Timestamp,
) -> Result<Option<Option<jiff_sqlx::Timestamp>>, AppError> {
    Ok(sqlx::query_scalar(
        "INSERT INTO login_lockouts AS l (user_id, failed_count, last_failed_at, updated_at)
         VALUES ($1, 1, $2, $2)
         ON CONFLICT (user_id) DO UPDATE SET
           failed_count = (l.failed_count + 1) % 5,
           lock_level = CASE WHEN l.failed_count = 4 THEN LEAST(l.lock_level, 2147483646) + 1 ELSE l.lock_level END,
           locked_until = CASE WHEN l.failed_count = 4 THEN
             $2 + LEAST(interval '15 minutes' * (1 << LEAST(l.lock_level, 7)), interval '24 hours') END,
           last_failed_at = $2, updated_at = $2
         WHERE l.locked_until IS NULL OR l.locked_until <= $2
         RETURNING locked_until",
    )
    .bind(id)
    .bind(now.to_sqlx())
    .fetch_optional(conn)
    .await?)
}

pub async fn reset_if_unlocked(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<Timestamp>, AppError> {
    let until: Option<jiff_sqlx::Timestamp> =
        sqlx::query_scalar("SELECT locked_until FROM login_lockouts WHERE user_id = $1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut *conn)
            .await?
            .flatten();
    if let Some(until) = until
        .map(jiff_sqlx::Timestamp::to_jiff)
        .filter(|at| *at > Timestamp::now())
    {
        return Ok(Some(until));
    }
    clear(conn, id).await?;
    Ok(None)
}

pub async fn clear(conn: &mut PgConnection, id: Uuid) -> Result<bool, AppError> {
    Ok(sqlx::query_scalar::<_, bool>(
        "DELETE FROM login_lockouts WHERE user_id = $1 RETURNING locked_until IS NOT NULL",
    )
    .bind(id)
    .fetch_optional(conn)
    .await?
    .unwrap_or(false))
}
