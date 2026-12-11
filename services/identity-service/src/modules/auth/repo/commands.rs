use jiff::Timestamp;
use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

pub use super::session_repo::{
    NewSession, cleanup_expired_records, create_session, revoke_all_other_sessions, revoke_session,
    revoke_session_family, slide_session, update_session_token,
};

pub async fn update_user_password(
    pool: &PgPool,
    user_id: Uuid,
    password_hash: &str,
) -> Result<(), AppError> {
    sqlx::query("UPDATE users SET password_hash = $1, updated_at = now() WHERE id = $2")
        .bind(password_hash)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn touch_last_login(pool: &PgPool, user_id: Uuid) -> Result<(), AppError> {
    sqlx::query("UPDATE users SET last_login_at = now(), updated_at = now() WHERE id = $1")
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn link_oauth_account(
    pool: &PgPool,
    user_id: Uuid,
    provider: &str,
    provider_user_id: &str,
    email: &str,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO oauth_accounts (user_id, provider, provider_user_id, email)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (provider, provider_user_id) DO NOTHING",
    )
    .bind(user_id)
    .bind(provider)
    .bind(provider_user_id)
    .bind(email)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn create_user_from_oauth(
    pool: &PgPool,
    identifier: &str,
    provider: &str,
    provider_user_id: &str,
    email: &str,
    role_code: Option<&str>,
) -> Result<Uuid, AppError> {
    let mut tx = pool.begin().await?;
    let user_id: Uuid = sqlx::query_scalar(
        "INSERT INTO users (identifier, is_active) VALUES ($1, true) RETURNING id",
    )
    .bind(identifier)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO oauth_accounts (user_id, provider, provider_user_id, email)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(user_id)
    .bind(provider)
    .bind(provider_user_id)
    .bind(email)
    .execute(&mut *tx)
    .await?;
    if let Some(code) = role_code {
        sqlx::query(
            "INSERT INTO user_roles (user_id, role_id)
             SELECT $1, id FROM roles WHERE code = $2
             ON CONFLICT DO NOTHING",
        )
        .bind(user_id)
        .bind(code)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(user_id)
}

pub async fn create_password_reset_token(
    pool: &PgPool,
    user_id: Uuid,
    token_hash: &str,
    expires_at: Timestamp,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO password_reset_tokens (user_id, token_hash, expires_at)
         VALUES ($1, $2, $3)",
    )
    .bind(user_id)
    .bind(token_hash)
    .bind(expires_at.to_sqlx())
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn consume_reset_token_and_update_password(
    pool: &PgPool,
    token_id: Uuid,
    user_id: Uuid,
    password_hash: &str,
) -> Result<bool, AppError> {
    let mut tx = pool.begin().await?;
    let claimed = sqlx::query(
        "UPDATE password_reset_tokens
         SET used_at = now()
         WHERE id = $1 AND used_at IS NULL AND expires_at > now()",
    )
    .bind(token_id)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if claimed == 0 {
        return Ok(false);
    }
    sqlx::query("UPDATE users SET password_hash = $1, updated_at = now() WHERE id = $2")
        .bind(password_hash)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE auth_sessions
         SET revoked_at = now(), updated_at = now()
         WHERE user_id = $1 AND revoked_at IS NULL",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(true)
}
