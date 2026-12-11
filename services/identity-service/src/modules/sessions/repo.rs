use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::domain::AuthSessionResponseDto;

#[derive(FromRow)]
struct SessionRow {
    id: Uuid,
    user_id: Uuid,
    user_agent: Option<String>,
    ip_address: Option<String>,
    expires_at: jiff_sqlx::Timestamp,
    last_used_at: jiff_sqlx::Timestamp,
    revoked_at: Option<jiff_sqlx::Timestamp>,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl From<SessionRow> for AuthSessionResponseDto {
    fn from(r: SessionRow) -> Self {
        Self {
            id: r.id.to_string(),
            user_id: r.user_id.to_string(),
            user_agent: r.user_agent,
            ip_address: r.ip_address,
            expires_at: r.expires_at.to_jiff(),
            last_used_at: r.last_used_at.to_jiff(),
            revoked_at: r.revoked_at.map(jiff_sqlx::Timestamp::to_jiff),
            created_at: r.created_at.to_jiff(),
            updated_at: r.updated_at.to_jiff(),
        }
    }
}

pub async fn user_exists(pool: &PgPool, user_id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM users WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub async fn session_exists(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let exists: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM auth_sessions WHERE id = $1)")
            .bind(id)
            .fetch_one(pool)
            .await?;
    Ok(exists)
}

pub async fn list_active_for_user(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<AuthSessionResponseDto>, AppError> {
    let rows: Vec<SessionRow> = sqlx::query_as(
        "SELECT id, user_id, user_agent, ip_address, expires_at, last_used_at,
                revoked_at, created_at, updated_at
         FROM auth_sessions
         WHERE user_id = $1
           AND revoked_at IS NULL
           AND expires_at > now()
           AND absolute_expires_at > now()
         ORDER BY last_used_at DESC, id ASC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub async fn revoke_all_for_user(pool: &PgPool, user_id: Uuid) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE auth_sessions
         SET revoked_at = now(), updated_at = now()
         WHERE user_id = $1 AND revoked_at IS NULL",
    )
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(())
}
