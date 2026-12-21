use jiff::Timestamp;
use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

pub use super::session_repo::{find_session_by_token_hash, find_session_with_user};
use crate::modules::auth::domain::VerifiedUser;

#[derive(FromRow)]
struct UserRow {
    id: Uuid,
    identifier: String,
    password_hash: Option<String>,
    is_active: bool,
    deleted_at: Option<jiff_sqlx::Timestamp>,
    profile_email: Option<String>,
    profile_name: Option<String>,
    has_profile: bool,
}

const USER_SELECT: &str = "SELECT u.id, u.identifier, u.password_hash, u.is_active, u.deleted_at, p.email AS profile_email, p.name AS profile_name, (p.id IS NOT NULL) AS has_profile FROM users u LEFT JOIN profiles p ON p.user_id = u.id";

async fn hydrate_user(
    pool: &PgPool,
    row: Option<UserRow>,
) -> Result<Option<VerifiedUser>, AppError> {
    let Some(r) = row else {
        return Ok(None);
    };
    let role_codes: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT ro.code FROM user_roles ur JOIN roles ro ON ro.id = ur.role_id WHERE ur.user_id = $1 ORDER BY ro.code",
    )
    .bind(r.id)
    .fetch_all(pool)
    .await?;
    Ok(Some(VerifiedUser {
        id: r.id,
        identifier: r.identifier,
        password_hash: r.password_hash,
        is_active: r.is_active,
        deleted_at: r.deleted_at.map(jiff_sqlx::Timestamp::to_jiff),
        profile_email: r.profile_email,
        profile_name: r.profile_name,
        has_profile: r.has_profile,
        role_codes,
    }))
}

pub async fn find_user_by_identifier(
    pool: &PgPool,
    identifier: &str,
) -> Result<Option<VerifiedUser>, AppError> {
    let sql = format!("{USER_SELECT} WHERE u.identifier = $1");
    let row: Option<UserRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(identifier)
        .fetch_optional(pool)
        .await?;
    hydrate_user(pool, row).await
}

pub async fn find_user_by_id(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<VerifiedUser>, AppError> {
    let sql = format!("{USER_SELECT} WHERE u.id = $1");
    let row: Option<UserRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(user_id)
        .fetch_optional(pool)
        .await?;
    hydrate_user(pool, row).await
}

pub async fn find_user_by_email(
    pool: &PgPool,
    email: &str,
) -> Result<Option<VerifiedUser>, AppError> {
    let sql = format!(
        "{USER_SELECT} WHERE lower(p.email) = lower($1) OR lower(u.identifier) = lower($1) ORDER BY (p.email IS NOT NULL) DESC LIMIT 1"
    );
    let row: Option<UserRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(email)
        .fetch_optional(pool)
        .await?;
    hydrate_user(pool, row).await
}

pub async fn find_oauth_account_user_id(
    pool: &PgPool,
    provider: &str,
    provider_user_id: &str,
) -> Result<Option<Uuid>, AppError> {
    let user_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT user_id FROM oauth_accounts WHERE provider = $1 AND provider_user_id = $2",
    )
    .bind(provider)
    .bind(provider_user_id)
    .fetch_optional(pool)
    .await?;
    Ok(user_id)
}

pub async fn find_active_password_reset_token(
    pool: &PgPool,
    token_hash: &str,
    now: Timestamp,
) -> Result<Option<(Uuid, Uuid, String)>, AppError> {
    let row: Option<(Uuid, Uuid, String)> = sqlx::query_as(
        "SELECT t.id, t.user_id, u.identifier FROM password_reset_tokens t JOIN users u ON u.id = t.user_id WHERE t.token_hash = $1 AND t.used_at IS NULL AND t.expires_at > $2 AND u.deleted_at IS NULL LIMIT 1",
    )
    .bind(token_hash)
    .bind(now.to_sqlx())
    .fetch_optional(pool)
    .await?;
    Ok(row)
}
