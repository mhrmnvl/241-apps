use service_kit::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::EmployeePositionDto;
use crate::modules::position_categories::domain::PositionCategoryDto;
use crate::modules::positions::domain::{OfficialCode, PositionDto};

const LINK_SELECT: &str = "\
    SELECT ep.id, ep.position_id, ep.hire_date, ep.is_primary, \
           p.name AS position_name, p.code::text AS position_code, p.is_active AS position_is_active, \
           c.id AS category_id, c.code AS category_code, c.name AS category_name \
    FROM employee_positions ep \
    JOIN positions p ON p.id = ep.position_id AND p.deleted_at IS NULL \
    JOIN position_categories c ON c.id = p.category_id AND c.deleted_at IS NULL";

#[derive(FromRow)]
struct EmployeePositionRow {
    id: Uuid,
    position_id: Uuid,
    hire_date: jiff_sqlx::Date,
    is_primary: bool,
    position_name: String,
    position_code: Option<OfficialCode>,
    position_is_active: bool,
    category_id: Uuid,
    category_code: String,
    category_name: String,
}

impl From<EmployeePositionRow> for EmployeePositionDto {
    fn from(r: EmployeePositionRow) -> Self {
        Self {
            id: r.id,
            position_id: r.position_id,
            hire_date: r.hire_date.to_jiff(),
            is_primary: r.is_primary,
            position: PositionDto {
                id: r.position_id,
                name: r.position_name,
                code: r.position_code,
                is_active: r.position_is_active,
                category: PositionCategoryDto {
                    id: r.category_id,
                    code: r.category_code,
                    name: r.category_name,
                },
            },
        }
    }
}

pub(super) async fn fetch_link(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<EmployeePositionDto, AppError> {
    let sql = format!("{LINK_SELECT} WHERE ep.id = $1 AND ep.deleted_at IS NULL");
    let row: EmployeePositionRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_one(&mut **tx)
        .await?;
    Ok(row.into())
}

pub(in crate::modules::employee_positions) async fn list_by_employee(
    pool: &PgPool,
    emp_id: Uuid,
) -> Result<Vec<EmployeePositionDto>, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM employees WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(emp_id)
    .fetch_one(pool)
    .await?;
    if !exists {
        return Err(AppError::not_found("EMPLOYEE_NOT_FOUND"));
    }
    let sql = sqlx::AssertSqlSafe(format!(
        "{LINK_SELECT} WHERE ep.employee_id = $1 AND ep.deleted_at IS NULL AND p.is_active = true \
         ORDER BY ep.is_primary DESC, ep.hire_date DESC, ep.id ASC"
    ));
    let rows: Vec<EmployeePositionRow> = sqlx::query_as(sql).bind(emp_id).fetch_all(pool).await?;
    Ok(rows.into_iter().map(EmployeePositionDto::from).collect())
}
