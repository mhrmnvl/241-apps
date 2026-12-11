use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

use crate::catalog;
use crate::modules::users::domain::{UserPublicResponseDto, UserStatsResponseDto};

#[derive(FromRow)]
pub(super) struct UserRow {
    id: Uuid,
    identifier: String,
    is_active: bool,
    last_login_at: Option<jiff_sqlx::Timestamp>,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl From<UserRow> for UserPublicResponseDto {
    fn from(r: UserRow) -> Self {
        Self {
            id: r.id.to_string(),
            identifier: r.identifier,
            is_active: r.is_active,
            last_login_at: r.last_login_at.map(jiff_sqlx::Timestamp::to_jiff),
            created_at: r.created_at.to_jiff(),
            updated_at: r.updated_at.to_jiff(),
        }
    }
}

pub async fn is_user_break_glass(pool: &PgPool, user_id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM user_roles ur
            JOIN roles r ON r.id = ur.role_id
            WHERE ur.user_id = $1 AND r.code = $2
         )",
    )
    .bind(user_id)
    .bind(catalog::break_glass_role_code())
    .fetch_one(pool)
    .await?;
    Ok(exists)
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

fn apply_filters(qb: &mut QueryBuilder<Postgres>, role_code: Option<&str>, search: Option<&str>) {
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
