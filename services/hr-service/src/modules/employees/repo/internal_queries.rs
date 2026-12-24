use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::super::domain::{
    EmployeeDirectoryDto, EmployeeNumbersDto, EmployeeRefDto, PublicSummaryPositionRow,
};

#[derive(FromRow)]
struct NumbersRow {
    nip: Option<String>,
    nuptk: Option<String>,
}

#[derive(FromRow)]
struct RefRow {
    id: Uuid,
    user_id: Uuid,
    nip: Option<String>,
}

#[derive(FromRow)]
struct DirPositionRow {
    employee_id: Uuid,
    position_name: String,
}

#[derive(FromRow)]
struct PublicPositionRow {
    employee_id: Uuid,
    user_id: Uuid,
    position_name: String,
    is_principal: bool,
    category_code: String,
}

pub(in crate::modules::employees) async fn find_employee_id_by_user_id(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    Ok(
        sqlx::query_scalar("SELECT id FROM employees WHERE user_id = $1 AND deleted_at IS NULL")
            .bind(user_id)
            .fetch_optional(pool)
            .await?,
    )
}

pub(in crate::modules::employees) async fn find_numbers_by_user_id(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<EmployeeNumbersDto, AppError> {
    let row: Option<NumbersRow> = sqlx::query_as(
        "SELECT nip, nuptk FROM employees WHERE user_id = $1 AND deleted_at IS NULL",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map_or(
        EmployeeNumbersDto {
            nip: None,
            nuptk: None,
        },
        |r| EmployeeNumbersDto {
            nip: r.nip,
            nuptk: r.nuptk,
        },
    ))
}

pub(in crate::modules::employees) async fn list_refs_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<EmployeeRefDto>, AppError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<RefRow> = sqlx::query_as(
        "SELECT id, user_id, nip
         FROM employees
         WHERE id = ANY($1) AND deleted_at IS NULL
         ORDER BY id ASC",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| EmployeeRefDto {
            id: r.id,
            user_id: r.user_id,
            nip: r.nip,
        })
        .collect())
}

pub(in crate::modules::employees) async fn employee_exists(
    pool: &PgPool,
    id: Uuid,
) -> Result<bool, AppError> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM employees WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(pool)
    .await?)
}

pub(crate) async fn list_roster_user_ids(pool: &PgPool) -> Result<Vec<Uuid>, AppError> {
    Ok(
        sqlx::query_scalar(
            "SELECT user_id FROM employees WHERE deleted_at IS NULL ORDER BY id ASC",
        )
        .fetch_all(pool)
        .await?,
    )
}

pub(in crate::modules::employees) async fn list_directory(
    pool: &PgPool,
) -> Result<Vec<EmployeeDirectoryDto>, AppError> {
    let employees: Vec<RefRow> = sqlx::query_as(
        "SELECT id, user_id, nip FROM employees WHERE deleted_at IS NULL ORDER BY id ASC",
    )
    .fetch_all(pool)
    .await?;
    let pos_rows: Vec<DirPositionRow> = sqlx::query_as(
        "SELECT ep.employee_id, p.name AS position_name
         FROM employee_positions ep
         JOIN employees e ON e.id = ep.employee_id AND e.deleted_at IS NULL
         JOIN positions p
           ON p.id = ep.position_id AND p.deleted_at IS NULL AND p.is_active = true
         JOIN position_categories c ON c.id = p.category_id AND c.deleted_at IS NULL
         WHERE ep.deleted_at IS NULL
         ORDER BY ep.employee_id ASC, p.code IS NULL, ep.is_primary DESC, ep.hire_date DESC, ep.id ASC",
    )
    .fetch_all(pool)
    .await?;
    let mut by_emp: HashMap<Uuid, Vec<String>> = HashMap::new();
    let mut seen: HashMap<Uuid, HashSet<String>> = HashMap::new();
    for row in pos_rows {
        let entry = seen.entry(row.employee_id).or_default();
        if entry.insert(row.position_name.clone()) {
            by_emp
                .entry(row.employee_id)
                .or_default()
                .push(row.position_name);
        }
    }
    Ok(employees
        .into_iter()
        .map(|emp| EmployeeDirectoryDto {
            positions: by_emp.remove(&emp.id).unwrap_or_default(),
            id: emp.id,
            user_id: emp.user_id,
            nip: emp.nip,
        })
        .collect())
}

pub(in crate::modules::employees) async fn fetch_public_summary_source(
    pool: &PgPool,
) -> Result<(i64, Vec<PublicSummaryPositionRow>), AppError> {
    let total_employees: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM employees WHERE deleted_at IS NULL")
            .fetch_one(pool)
            .await?;
    let rows: Vec<PublicPositionRow> = sqlx::query_as(
        "SELECT ep.employee_id, e.user_id, p.name AS position_name,
                COALESCE(p.code = 'PRINCIPAL', false) AS is_principal, c.code AS category_code
         FROM employee_positions ep
         JOIN employees e ON e.id = ep.employee_id AND e.deleted_at IS NULL
         JOIN positions p
           ON p.id = ep.position_id AND p.deleted_at IS NULL AND p.is_active = true
         JOIN position_categories c ON c.id = p.category_id AND c.deleted_at IS NULL
         WHERE ep.deleted_at IS NULL",
    )
    .fetch_all(pool)
    .await?;
    let mapped = rows
        .into_iter()
        .map(|r| PublicSummaryPositionRow {
            employee_id: r.employee_id,
            user_id: r.user_id,
            position_name: r.position_name,
            is_principal: r.is_principal,
            category_code: r.category_code,
        })
        .collect();
    Ok((total_employees, mapped))
}
