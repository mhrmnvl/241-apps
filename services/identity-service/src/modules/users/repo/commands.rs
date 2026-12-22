use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::queries::UserRow;
use crate::modules::users::domain::UserPublicResponseDto;

pub async fn create_user(
    pool: &PgPool,
    identifier: &str,
    password_hash: &str,
) -> Result<UserPublicResponseDto, AppError> {
    let row: Result<UserRow, sqlx::Error> = sqlx::query_as(
        "INSERT INTO users (identifier, password_hash, is_active)
         VALUES ($1, $2, true)
         RETURNING id, identifier, is_active, last_login_at, created_at, updated_at",
    )
    .bind(identifier)
    .bind(password_hash)
    .fetch_one(pool)
    .await;
    match row {
        Ok(u) => Ok(u.into()),
        Err(err) if is_unique_violation(&err) => Err(AppError::conflict(
            "USER_IDENTIFIER_EXISTS",
            "User identifier already exists",
        )),
        Err(err) => Err(err.into()),
    }
}

pub async fn update_user(
    pool: &PgPool,
    id: Uuid,
    identifier: Option<&str>,
    password_hash: Option<&str>,
) -> Result<Option<UserPublicResponseDto>, AppError> {
    let mut tx = pool.begin().await?;
    let row: Result<Option<UserRow>, sqlx::Error> = sqlx::query_as(
        "UPDATE users
         SET identifier = COALESCE($2, identifier),
             password_hash = COALESCE($3, password_hash),
             updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id, identifier, is_active, last_login_at, created_at, updated_at",
    )
    .bind(id)
    .bind(identifier)
    .bind(password_hash)
    .fetch_optional(&mut *tx)
    .await;
    let updated = match row {
        Ok(Some(u)) => u,
        Ok(None) => return Ok(None),
        Err(err) if is_unique_violation(&err) => {
            return Err(AppError::conflict(
                "USER_IDENTIFIER_EXISTS",
                "User identifier already exists",
            ));
        }
        Err(err) => return Err(err.into()),
    };
    if password_hash.is_some() {
        crate::modules::auth::lockout::unlock(&mut tx, id, None).await?;
        sqlx::query(
            "UPDATE auth_sessions
             SET revoked_at = now(), updated_at = now()
             WHERE user_id = $1 AND revoked_at IS NULL",
        )
        .bind(id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(Some(updated.into()))
}

pub async fn soft_delete_user(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let mut tx = pool.begin().await?;
    let affected = sqlx::query(
        "UPDATE users
         SET deleted_at = now(), is_active = false, updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if affected == 0 {
        return Ok(false);
    }
    sqlx::query(
        "UPDATE auth_sessions
         SET revoked_at = now(), updated_at = now()
         WHERE user_id = $1 AND revoked_at IS NULL",
    )
    .bind(id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(true)
}

fn is_unique_violation(err: &sqlx::Error) -> bool {
    matches!(
        err,
        sqlx::Error::Database(db) if db.code().as_deref() == Some("23505")
    )
}
