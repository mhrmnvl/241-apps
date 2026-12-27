use jiff::Timestamp;
use jiff_sqlx::ToSqlx;
use service_kit::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

pub use super::session_repo::{find_session_by_token_hash, find_session_with_user};
use crate::modules::auth::domain::VerifiedUser;
use crate::modules::auth::session_policy::{is_applicant, is_staff};

#[derive(FromRow)]
struct UserRow {
    id: Uuid,
    username: String,
    password_hash: Option<String>,
    is_active: bool,
    deleted_at: Option<jiff_sqlx::Timestamp>,
    profile_email: Option<String>,
    profile_name: Option<String>,
    has_profile: bool,
}

const USER_SELECT: &str = "SELECT u.id, u.username, u.password_hash, u.is_active, u.deleted_at, p.email AS profile_email, p.name AS profile_name, (p.id IS NOT NULL) AS has_profile FROM users u LEFT JOIN profiles p ON p.user_id = u.id";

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
        username: r.username,
        password_hash: r.password_hash,
        is_active: r.is_active,
        deleted_at: r.deleted_at.map(jiff_sqlx::Timestamp::to_jiff),
        profile_email: r.profile_email,
        profile_name: r.profile_name,
        has_profile: r.has_profile,
        role_codes,
    }))
}

pub async fn list_role_names(pool: &PgPool, user_id: Uuid) -> Result<Vec<String>, AppError> {
    let names = sqlx::query_scalar(
        "SELECT r.name FROM user_roles ur JOIN roles r ON r.id = ur.role_id WHERE ur.user_id = $1 ORDER BY r.code",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(names)
}

pub async fn find_user_by_login(
    pool: &PgPool,
    login: &str,
) -> Result<Option<VerifiedUser>, AppError> {
    let sql = if login.contains('@') {
        format!(
            "{USER_SELECT} WHERE u.id IN (
            SELECT user_id FROM profiles WHERE lower(email) = lower($1)
            UNION ALL
            SELECT a.id FROM users a LEFT JOIN profiles ap ON ap.user_id = a.id
            WHERE lower(a.username) = lower($1) AND ap.email IS NULL
        ) LIMIT 2"
        )
    } else {
        format!("{USER_SELECT} WHERE lower(u.username) = lower($1)")
    };
    let mut rows: Vec<UserRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(login.trim())
        .fetch_all(pool)
        .await?;
    if rows.len() != 1 {
        return Ok(None);
    }
    let user = hydrate_user(pool, rows.pop()).await?;
    Ok(user.filter(|u| {
        !login.contains('@')
            || u.profile_email.is_some()
            || (is_applicant(&u.role_codes) && !is_staff(&u.role_codes))
    }))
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
        "{USER_SELECT} WHERE lower(p.email) = lower($1) OR lower(u.username) = lower($1) ORDER BY (p.email IS NOT NULL) DESC LIMIT 1"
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
        "SELECT t.id, t.user_id, u.username FROM password_reset_tokens t JOIN users u ON u.id = t.user_id WHERE t.token_hash = $1 AND t.used_at IS NULL AND t.expires_at > $2 AND u.deleted_at IS NULL LIMIT 1",
    )
    .bind(token_hash)
    .bind(now.to_sqlx())
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn password_hash_counts(pool: &PgPool) -> Result<(i64, i64, i64), AppError> {
    Ok(sqlx::query_as(
        "SELECT count(*) FILTER (WHERE password_hash LIKE '$argon2id$%'),
                count(*) FILTER (WHERE left(password_hash, 4) IN ('$2a$', '$2b$', '$2y$')),
                count(*) FILTER (WHERE password_hash IS NULL)
         FROM users",
    )
    .fetch_one(pool)
    .await?)
}
