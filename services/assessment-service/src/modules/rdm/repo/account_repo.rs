use std::collections::HashMap;

use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RdmAccountRecord {
    pub user_id: Uuid,
    pub username: String,
    pub password_ciphertext: String,
    pub verified_at: Option<Timestamp>,
}

#[derive(sqlx::FromRow)]
struct RdmAccountRow {
    user_id: Uuid,
    username: String,
    password_ciphertext: String,
    verified_at: Option<jiff_sqlx::Timestamp>,
}

impl From<RdmAccountRow> for RdmAccountRecord {
    fn from(row: RdmAccountRow) -> Self {
        Self {
            user_id: row.user_id,
            username: row.username,
            password_ciphertext: row.password_ciphertext,
            verified_at: row.verified_at.map(jiff_sqlx::Timestamp::to_jiff),
        }
    }
}

pub async fn find_account_by_user(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<RdmAccountRecord>, AppError> {
    let row = sqlx::query_as::<_, RdmAccountRow>(
        "SELECT user_id, username, password_ciphertext, verified_at \
         FROM rdm_accounts WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

pub async fn find_accounts_by_users(
    pool: &PgPool,
    user_ids: &[Uuid],
) -> Result<HashMap<Uuid, RdmAccountRecord>, AppError> {
    if user_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows = sqlx::query_as::<_, RdmAccountRow>(
        "SELECT user_id, username, password_ciphertext, verified_at \
         FROM rdm_accounts WHERE user_id = ANY($1)",
    )
    .bind(user_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| (row.user_id, RdmAccountRecord::from(row)))
        .collect())
}

pub async fn upsert_account(
    pool: &PgPool,
    user_id: Uuid,
    username: &str,
    password_ciphertext: &str,
    verified_at: Timestamp,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO rdm_accounts (user_id, username, password_ciphertext, verified_at, updated_at) \
         VALUES ($1, $2, $3, $4, NOW()) \
         ON CONFLICT (user_id) DO UPDATE SET \
             username = EXCLUDED.username, \
             password_ciphertext = EXCLUDED.password_ciphertext, \
             verified_at = EXCLUDED.verified_at, \
             updated_at = NOW()",
    )
    .bind(user_id)
    .bind(username)
    .bind(password_ciphertext)
    .bind(jiff_sqlx::Timestamp::from(verified_at))
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn mark_account_unverified(pool: &PgPool, user_id: Uuid) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE rdm_accounts SET verified_at = NULL, updated_at = NOW() WHERE user_id = $1",
    )
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(())
}
