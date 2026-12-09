use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

use super::domain::{UserPublicResponseDto, UserStatsResponseDto};

#[derive(FromRow)]
struct UserRow {
    id: Uuid,
    identifier: String,
    is_active: bool,
    last_login_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<UserRow> for UserPublicResponseDto {
    fn from(r: UserRow) -> Self {
        Self {
            id: r.id.to_string(),
            identifier: r.identifier,
            is_active: r.is_active,
            last_login_at: r.last_login_at,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

pub async fn list_users(
    pool: &PgPool,
    role_code: Option<&str>,
    search: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<(Vec<UserPublicResponseDto>, i64), AppError> {
    let mut count_qb = QueryBuilder::<Postgres>::new(
        "SELECT COUNT(*) FROM users u LEFT JOIN profiles p ON p.user_id = u.id WHERE u.deleted_at IS NULL",
    );
    apply_filters(&mut count_qb, role_code, search);
    let total: i64 = count_qb.build_query_scalar().fetch_one(pool).await?;

    let mut qb = QueryBuilder::<Postgres>::new(
        "SELECT u.id, u.identifier, u.is_active, u.last_login_at, u.created_at, u.updated_at
         FROM users u
         LEFT JOIN profiles p ON p.user_id = u.id
         WHERE u.deleted_at IS NULL",
    );
    apply_filters(&mut qb, role_code, search);
    qb.push(" ORDER BY u.created_at DESC, u.id ASC LIMIT ")
        .push_bind(limit)
        .push(" OFFSET ")
        .push_bind(offset);

    let rows: Vec<UserRow> = qb.build_query_as().fetch_all(pool).await?;
    Ok((rows.into_iter().map(Into::into).collect(), total))
}

fn apply_filters<'a>(
    qb: &mut QueryBuilder<'a, Postgres>,
    role_code: Option<&'a str>,
    search: Option<&'a str>,
) {
    if let Some(code) = role_code.map(str::trim).filter(|s| !s.is_empty()) {
        qb.push(
            " AND EXISTS (SELECT 1 FROM user_roles ur JOIN roles r ON r.id = ur.role_id WHERE ur.user_id = u.id AND r.code = ",
        )
        .push_bind(code)
        .push(")");
    }
    if let Some(term) = search.map(str::trim).filter(|s| !s.is_empty()) {
        let pattern = format!("%{term}%");
        qb.push(" AND (u.identifier ILIKE ")
            .push_bind(pattern.clone())
            .push(" OR p.name ILIKE ")
            .push_bind(pattern)
            .push(")");
    }
}

pub async fn get_stats(pool: &PgPool) -> Result<UserStatsResponseDto, AppError> {
    let row: (i64, i64, i64) = sqlx::query_as(
        "SELECT COUNT(*)::bigint,
                COUNT(*) FILTER (WHERE is_active)::bigint,
                COUNT(*) FILTER (WHERE NOT is_active)::bigint
         FROM users
         WHERE deleted_at IS NULL",
    )
    .fetch_one(pool)
    .await?;
    Ok(UserStatsResponseDto {
        total: row.0,
        active: row.1,
        inactive: row.2,
    })
}

pub async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<UserPublicResponseDto>, AppError> {
    let row: Option<UserRow> = sqlx::query_as(
        "SELECT id, identifier, is_active, last_login_at, created_at, updated_at
         FROM users
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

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
    .fetch_optional(pool)
    .await;
    match row {
        Ok(opt) => Ok(opt.map(Into::into)),
        Err(err) if is_unique_violation(&err) => Err(AppError::conflict(
            "USER_IDENTIFIER_EXISTS",
            "User identifier already exists",
        )),
        Err(err) => Err(err.into()),
    }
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
