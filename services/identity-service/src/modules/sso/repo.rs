use jiff::Timestamp;
use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::domain::AuthCodeRecord;

#[derive(FromRow)]
struct AuthCodeRow {
    id: Uuid,
    parent_session_id: Uuid,
    app_key: String,
    redirect_uri: String,
    code_challenge: String,
    expires_at: jiff_sqlx::Timestamp,
    used_at: Option<jiff_sqlx::Timestamp>,
    child_session_id: Option<Uuid>,
}

impl From<AuthCodeRow> for AuthCodeRecord {
    fn from(r: AuthCodeRow) -> Self {
        Self {
            id: r.id,
            parent_session_id: r.parent_session_id,
            app_key: r.app_key,
            redirect_uri: r.redirect_uri,
            code_challenge: r.code_challenge,
            expires_at: r.expires_at.to_jiff(),
            used_at: r.used_at.map(jiff_sqlx::Timestamp::to_jiff),
            child_session_id: r.child_session_id,
        }
    }
}

pub async fn create_authorization_code(
    pool: &PgPool,
    code_hash: &str,
    parent_session_id: Uuid,
    app_key: &str,
    redirect_uri: &str,
    code_challenge: &str,
    expires_at: Timestamp,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO sso_authorization_codes
            (code_hash, parent_session_id, app_key, redirect_uri, code_challenge, expires_at)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(code_hash)
    .bind(parent_session_id)
    .bind(app_key)
    .bind(redirect_uri)
    .bind(code_challenge)
    .bind(expires_at.to_sqlx())
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn find_authorization_code(
    pool: &PgPool,
    code_hash: &str,
) -> Result<Option<AuthCodeRecord>, AppError> {
    let row: Option<AuthCodeRow> = sqlx::query_as(
        "SELECT id, parent_session_id, app_key, redirect_uri, code_challenge,
                expires_at, used_at, child_session_id
         FROM sso_authorization_codes
         WHERE code_hash = $1",
    )
    .bind(code_hash)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

pub async fn claim_authorization_code(
    pool: &PgPool,
    code_id: Uuid,
    child_session_id: Uuid,
    now: Timestamp,
) -> Result<bool, AppError> {
    let res = sqlx::query(
        "UPDATE sso_authorization_codes
         SET used_at = $1, child_session_id = $2
         WHERE id = $3 AND used_at IS NULL AND expires_at > $1",
    )
    .bind(now.to_sqlx())
    .bind(child_session_id)
    .bind(code_id)
    .execute(pool)
    .await?;
    Ok(res.rows_affected() > 0)
}
