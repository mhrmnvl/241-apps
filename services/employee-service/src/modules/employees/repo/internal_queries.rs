use service_kit::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::super::domain::{ActivePositionRow, EmployeeNumbersDto, EmployeeRefDto};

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
struct PositionRow {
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

pub(in crate::modules::employees) async fn list_refs(
    pool: &PgPool,
) -> Result<Vec<EmployeeRefDto>, AppError> {
    let rows: Vec<RefRow> = sqlx::query_as(
        "SELECT id, user_id, nip FROM employees WHERE deleted_at IS NULL ORDER BY id ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| EmployeeRefDto {
            id: row.id,
            user_id: row.user_id,
            nip: row.nip,
        })
        .collect())
}

pub(in crate::modules::employees) async fn count_employees(pool: &PgPool) -> Result<i64, AppError> {
    let total = sqlx::query_scalar("SELECT COUNT(*) FROM employees WHERE deleted_at IS NULL")
        .fetch_one(pool)
        .await?;
    Ok(total)
}

pub(in crate::modules::employees) async fn list_active_positions(
    pool: &PgPool,
) -> Result<Vec<ActivePositionRow>, AppError> {
    let rows: Vec<PositionRow> = sqlx::query_as(
        "SELECT ep.employee_id, e.user_id, p.name AS position_name,
                COALESCE(p.code = 'PRINCIPAL', false) AS is_principal, c.code AS category_code
         FROM employee_positions ep
         JOIN employees e ON e.id = ep.employee_id AND e.deleted_at IS NULL
         JOIN positions p
           ON p.id = ep.position_id AND p.deleted_at IS NULL AND p.is_active = true
         JOIN position_categories c ON c.id = p.category_id AND c.deleted_at IS NULL
         WHERE ep.deleted_at IS NULL
         ORDER BY ep.employee_id ASC, ep.is_primary DESC, ep.hire_date DESC, ep.id ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| ActivePositionRow {
            employee_id: row.employee_id,
            user_id: row.user_id,
            position_name: row.position_name,
            is_principal: row.is_principal,
            category_code: row.category_code,
        })
        .collect())
}
