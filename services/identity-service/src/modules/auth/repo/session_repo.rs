use jiff::{SignedDuration, Timestamp};
use jiff_sqlx::ToSqlx;
use service_kit::error::AppError;
use sqlx::{FromRow, PgExecutor, PgPool};
use uuid::Uuid;

use crate::modules::auth::domain::SessionRecord;

#[derive(FromRow)]
struct SessionSqlRow {
    id: Uuid,
    user_id: Uuid,
    token_hash: String,
    previous_token_hash: Option<String>,
    previous_rotated_at: Option<jiff_sqlx::Timestamp>,
    user_agent: Option<String>,
    ip_address: Option<String>,
    expires_at: jiff_sqlx::Timestamp,
    absolute_expires_at: jiff_sqlx::Timestamp,
    revoked_at: Option<jiff_sqlx::Timestamp>,
    parent_session_id: Option<Uuid>,
    app_key: Option<String>,
    parent_revoked_at: Option<jiff_sqlx::Timestamp>,
    parent_expires_at: Option<jiff_sqlx::Timestamp>,
    parent_absolute_expires_at: Option<jiff_sqlx::Timestamp>,
    username: String,
    user_is_active: bool,
    user_deleted_at: Option<jiff_sqlx::Timestamp>,
}

impl From<SessionSqlRow> for SessionRecord {
    fn from(r: SessionSqlRow) -> Self {
        Self {
            id: r.id,
            user_id: r.user_id,
            token_hash: r.token_hash,
            previous_token_hash: r.previous_token_hash,
            previous_rotated_at: r.previous_rotated_at.map(jiff_sqlx::Timestamp::to_jiff),
            user_agent: r.user_agent,
            ip_address: r.ip_address,
            expires_at: r.expires_at.to_jiff(),
            absolute_expires_at: r.absolute_expires_at.to_jiff(),
            revoked_at: r.revoked_at.map(jiff_sqlx::Timestamp::to_jiff),
            parent_session_id: r.parent_session_id,
            app_key: r.app_key,
            parent_revoked_at: r.parent_revoked_at.map(jiff_sqlx::Timestamp::to_jiff),
            parent_expires_at: r.parent_expires_at.map(jiff_sqlx::Timestamp::to_jiff),
            parent_absolute_expires_at: r
                .parent_absolute_expires_at
                .map(jiff_sqlx::Timestamp::to_jiff),
            username: r.username,
            user_is_active: r.user_is_active,
            user_deleted_at: r.user_deleted_at.map(jiff_sqlx::Timestamp::to_jiff),
        }
    }
}

pub struct NewSession<'a> {
    pub id: Uuid,
    pub user_id: Uuid,
    pub token_hash: &'a str,
    pub user_agent: Option<&'a str>,
    pub ip_address: Option<&'a str>,
    pub expires_at: Timestamp,
    pub absolute_expires_at: Timestamp,
    pub parent_session_id: Option<Uuid>,
    pub app_key: Option<&'a str>,
}

const SESSION_SELECT: &str = "SELECT s.id, s.user_id, s.token_hash, s.previous_token_hash, s.previous_rotated_at, s.user_agent, s.ip_address, s.expires_at, s.absolute_expires_at, s.revoked_at, s.parent_session_id, s.app_key, p.revoked_at AS parent_revoked_at, p.expires_at AS parent_expires_at, p.absolute_expires_at AS parent_absolute_expires_at, u.username, u.is_active AS user_is_active, u.deleted_at AS user_deleted_at FROM auth_sessions s JOIN users u ON u.id = s.user_id LEFT JOIN auth_sessions p ON p.id = s.parent_session_id";

pub async fn find_session_with_user(
    pool: &PgPool,
    session_id: Uuid,
) -> Result<Option<SessionRecord>, AppError> {
    let sql = format!("{SESSION_SELECT} WHERE s.id = $1");
    let row: Option<SessionSqlRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(session_id)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(Into::into))
}

pub async fn find_session_by_token_hash(
    pool: &PgPool,
    token_hash: &str,
) -> Result<Option<SessionRecord>, AppError> {
    let sql = format!("{SESSION_SELECT} WHERE s.token_hash = $1 LIMIT 1");
    let row: Option<SessionSqlRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(token_hash)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(Into::into))
}

pub async fn create_session(pool: &PgPool, input: &NewSession<'_>) -> Result<(), AppError> {
    sqlx::query("INSERT INTO auth_sessions (id, user_id, token_hash, user_agent, ip_address, expires_at, absolute_expires_at, parent_session_id, app_key) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)")
        .bind(input.id).bind(input.user_id).bind(input.token_hash)
        .bind(input.user_agent).bind(input.ip_address).bind(input.expires_at.to_sqlx())
        .bind(input.absolute_expires_at.to_sqlx()).bind(input.parent_session_id).bind(input.app_key)
        .execute(pool).await?;
    Ok(())
}

pub async fn update_session_token(
    pool: &PgPool,
    session_id: Uuid,
    expected_token_hash: &str,
    new_token_hash: &str,
    now: Timestamp,
    expires_at: Timestamp,
) -> Result<bool, AppError> {
    let res = sqlx::query("UPDATE auth_sessions SET token_hash = $1, previous_token_hash = $2, previous_rotated_at = $3, last_used_at = $3, expires_at = $4, updated_at = $3 WHERE id = $5 AND token_hash = $2 AND revoked_at IS NULL")
        .bind(new_token_hash).bind(expected_token_hash).bind(now.to_sqlx()).bind(expires_at.to_sqlx()).bind(session_id)
        .execute(pool).await?;
    Ok(res.rows_affected() > 0)
}

pub async fn slide_session(
    pool: &PgPool,
    session_id: Uuid,
    expires_at: Timestamp,
    now: Timestamp,
) -> Result<(), AppError> {
    sqlx::query("UPDATE auth_sessions SET expires_at = $1, last_used_at = $2, updated_at = $2 WHERE id = $3 AND revoked_at IS NULL")
        .bind(expires_at.to_sqlx()).bind(now.to_sqlx()).bind(session_id).execute(pool).await?;
    Ok(())
}

pub async fn revoke_session(pool: &PgPool, session_id: Uuid) -> Result<(), AppError> {
    sqlx::query("UPDATE auth_sessions SET revoked_at = now(), updated_at = now() WHERE id = $1 AND revoked_at IS NULL")
        .bind(session_id).execute(pool).await?;
    Ok(())
}

pub async fn revoke_session_family(pool: &PgPool, session_id: Uuid) -> Result<(), AppError> {
    let parent: Option<Option<Uuid>> =
        sqlx::query_scalar("SELECT parent_session_id FROM auth_sessions WHERE id = $1")
            .bind(session_id)
            .fetch_optional(pool)
            .await?;
    let Some(parent_opt) = parent else {
        return Ok(());
    };
    let root = parent_opt.unwrap_or(session_id);
    sqlx::query("UPDATE auth_sessions SET revoked_at = now(), updated_at = now() WHERE (id = $1 OR parent_session_id = $1) AND revoked_at IS NULL")
        .bind(root).execute(pool).await?;
    Ok(())
}

pub async fn revoke_user_sessions(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE auth_sessions
         SET revoked_at = now(), updated_at = now()
         WHERE user_id = $1 AND revoked_at IS NULL",
    )
    .bind(user_id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn revoke_all_other_sessions(
    executor: impl PgExecutor<'_>,
    user_id: Uuid,
    keep_session_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE auth_sessions
         SET revoked_at = now(), updated_at = now()
         WHERE user_id = $1 AND id <> $2 AND revoked_at IS NULL",
    )
    .bind(user_id)
    .bind(keep_session_id)
    .execute(executor)
    .await?;
    Ok(())
}

pub async fn cleanup_expired_records(pool: &PgPool) -> Result<u64, AppError> {
    let cutoff = Timestamp::now()
        .checked_sub(SignedDuration::from_hours(30 * 24))
        .unwrap_or(Timestamp::MIN);
    let s = sqlx::query("DELETE FROM auth_sessions WHERE expires_at < $1 OR (revoked_at IS NOT NULL AND revoked_at < $1)")
        .bind(cutoff.to_sqlx()).execute(pool).await?.rows_affected();
    let c = sqlx::query("DELETE FROM sso_authorization_codes WHERE expires_at < now()")
        .execute(pool)
        .await?
        .rows_affected();
    let p = sqlx::query("DELETE FROM password_reset_tokens WHERE expires_at < now()")
        .execute(pool)
        .await?
        .rows_affected();
    Ok(s.saturating_add(c).saturating_add(p))
}
