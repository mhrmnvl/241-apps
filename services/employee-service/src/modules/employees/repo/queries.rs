use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::super::domain::{EmployeeRecord, EmployeeSummaryDto, NamedTotalDto};
use super::{BASE_SELECT, EmployeeBaseRow, fetch_active_positions, into_record};

#[derive(FromRow)]
struct NamedTotalRow {
    name: String,
    total: i64,
}

pub(in crate::modules::employees) async fn find_all_for_list(
    pool: &PgPool,
    employment_type_id: Option<Uuid>,
    position_category_id: Option<Uuid>,
    academic_ids: Option<&[Uuid]>,
) -> Result<Vec<EmployeeRecord>, AppError> {
    let sql = format!(
        "{BASE_SELECT}
         WHERE e.deleted_at IS NULL
           AND ($1::uuid IS NULL OR e.employment_type_id = $1)
           AND ($2::uuid[] IS NULL OR e.id = ANY($2))
           AND ($3::uuid IS NULL OR EXISTS (
               SELECT 1 FROM employee_positions ep
               JOIN positions p
                 ON p.id = ep.position_id AND p.deleted_at IS NULL AND p.is_active = true
               JOIN position_categories c
                 ON c.id = p.category_id AND c.deleted_at IS NULL
               WHERE ep.employee_id = e.id
                 AND ep.deleted_at IS NULL
                 AND ep.is_primary = true
                 AND p.category_id = $3
           ))
         ORDER BY e.id ASC"
    );
    let rows: Vec<EmployeeBaseRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(employment_type_id)
        .bind(academic_ids)
        .bind(position_category_id)
        .fetch_all(pool)
        .await?;
    let ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
    let mut positions = fetch_active_positions(pool, &ids, true).await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let pos = positions.remove(&row.id).unwrap_or_default();
            into_record(row, pos)
        })
        .collect())
}

pub(in crate::modules::employees) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<EmployeeRecord>, AppError> {
    let sql = format!("{BASE_SELECT} WHERE e.id = $1 AND e.deleted_at IS NULL");
    let Some(base): Option<EmployeeBaseRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?
    else {
        return Ok(None);
    };
    let mut positions = fetch_active_positions(pool, &[base.id], false).await?;
    let pos = positions.remove(&base.id).unwrap_or_default();
    Ok(Some(into_record(base, pos)))
}

pub(in crate::modules::employees) async fn find_by_user_id(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<EmployeeRecord>, AppError> {
    let sql = format!("{BASE_SELECT} WHERE e.user_id = $1 AND e.deleted_at IS NULL");
    let Some(base): Option<EmployeeBaseRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(user_id)
        .fetch_optional(pool)
        .await?
    else {
        return Ok(None);
    };
    let mut positions = fetch_active_positions(pool, &[base.id], false).await?;
    let pos = positions.remove(&base.id).unwrap_or_default();
    Ok(Some(into_record(base, pos)))
}

pub(in crate::modules::employees) async fn find_user_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    Ok(
        sqlx::query_scalar("SELECT user_id FROM employees WHERE id = $1 AND deleted_at IS NULL")
            .bind(id)
            .fetch_optional(pool)
            .await?,
    )
}

pub(in crate::modules::employees) async fn employment_type_exists(
    pool: &PgPool,
    id: Uuid,
) -> Result<bool, AppError> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM employment_types WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(pool)
    .await?)
}

pub(in crate::modules::employees) async fn find_position_active(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<bool>, AppError> {
    Ok(
        sqlx::query_scalar("SELECT is_active FROM positions WHERE id = $1 AND deleted_at IS NULL")
            .bind(id)
            .fetch_optional(pool)
            .await?,
    )
}

pub(in crate::modules::employees) async fn nip_exists(
    pool: &PgPool,
    nip: &str,
    exclude_id: Option<Uuid>,
) -> Result<bool, AppError> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS(
             SELECT 1 FROM employees
             WHERE nip = $1 AND deleted_at IS NULL AND ($2::uuid IS NULL OR id <> $2)
         )",
    )
    .bind(nip)
    .bind(exclude_id)
    .fetch_one(pool)
    .await?)
}

pub(in crate::modules::employees) async fn nuptk_exists(
    pool: &PgPool,
    nuptk: &str,
    exclude_id: Option<Uuid>,
) -> Result<bool, AppError> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS(
             SELECT 1 FROM employees
             WHERE nuptk = $1 AND deleted_at IS NULL AND ($2::uuid IS NULL OR id <> $2)
         )",
    )
    .bind(nuptk)
    .bind(exclude_id)
    .fetch_one(pool)
    .await?)
}

pub(in crate::modules::employees) async fn load_summary(
    pool: &PgPool,
) -> Result<EmployeeSummaryDto, AppError> {
    let active_total: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM employees WHERE deleted_at IS NULL")
            .fetch_one(pool)
            .await?;
    let by_et: Vec<NamedTotalRow> = sqlx::query_as(
        "SELECT et.name, COUNT(*)::bigint AS total
         FROM employees e
         JOIN employment_types et ON et.id = e.employment_type_id AND et.deleted_at IS NULL
         WHERE e.deleted_at IS NULL
         GROUP BY et.id, et.name
         ORDER BY et.name ASC, et.id ASC",
    )
    .fetch_all(pool)
    .await?;
    let by_cat: Vec<NamedTotalRow> = sqlx::query_as(
        "SELECT c.name, COUNT(*)::bigint AS total
         FROM employee_positions ep
         JOIN employees e ON e.id = ep.employee_id AND e.deleted_at IS NULL
         JOIN positions p
           ON p.id = ep.position_id AND p.deleted_at IS NULL AND p.is_active = true
         JOIN position_categories c ON c.id = p.category_id AND c.deleted_at IS NULL
         WHERE ep.deleted_at IS NULL AND ep.is_primary = true
         GROUP BY c.id, c.name
         ORDER BY c.name ASC, c.id ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(EmployeeSummaryDto {
        active_total,
        by_employment_type: by_et
            .into_iter()
            .map(|r| NamedTotalDto {
                name: r.name,
                total: r.total,
            })
            .collect(),
        by_position_category: by_cat
            .into_iter()
            .map(|r| NamedTotalDto {
                name: r.name,
                total: r.total,
            })
            .collect(),
    })
}
