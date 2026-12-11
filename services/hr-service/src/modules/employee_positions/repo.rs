use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::domain::{
    EmployeePositionDto, ValidatedCreateEmployeePosition, ValidatedUpdateEmployeePosition,
};
use crate::modules::position_categories::domain::PositionCategoryDto;
use crate::modules::positions::domain::PositionDto;

const LINK_SELECT: &str = "\
    SELECT ep.id, ep.position_id, ep.hire_date, ep.is_primary, \
           p.name AS position_name, p.is_active AS position_is_active, \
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

fn map_unique_error(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
    {
        return AppError::conflict(
            "EMPLOYEE_POSITION_EXISTS",
            "Jabatan tersebut sudah ditugaskan ke pegawai ini",
        );
    }
    AppError::from(err)
}

async fn lock_employee(tx: &mut Transaction<'_, Postgres>, emp_id: Uuid) -> Result<(), AppError> {
    let sql = "SELECT id FROM employees WHERE id = $1 AND deleted_at IS NULL FOR UPDATE";
    let found: Option<Uuid> = sqlx::query_scalar(sql)
        .bind(emp_id)
        .fetch_optional(&mut **tx)
        .await?;
    found
        .map(|_| ())
        .ok_or_else(|| AppError::not_found("Pegawai tidak ditemukan"))
}

async fn clear_other_primary(
    tx: &mut Transaction<'_, Postgres>,
    emp_id: Uuid,
    exclude_id: Option<Uuid>,
) -> Result<(), AppError> {
    let sql = "UPDATE employee_positions SET is_primary = false \
               WHERE employee_id = $1 AND deleted_at IS NULL AND is_primary = true \
                 AND ($2::uuid IS NULL OR id <> $2)";
    sqlx::query(sql)
        .bind(emp_id)
        .bind(exclude_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

async fn fetch_link(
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

pub(super) async fn list_by_employee(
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
        return Err(AppError::not_found("Pegawai tidak ditemukan"));
    }
    let sql = sqlx::AssertSqlSafe(format!(
        "{LINK_SELECT} WHERE ep.employee_id = $1 AND ep.deleted_at IS NULL AND p.is_active = true \
         ORDER BY ep.is_primary DESC, ep.hire_date DESC, ep.id ASC"
    ));
    let rows: Vec<EmployeePositionRow> = sqlx::query_as(sql).bind(emp_id).fetch_all(pool).await?;
    Ok(rows.into_iter().map(EmployeePositionDto::from).collect())
}

pub(super) async fn insert(
    pool: &PgPool,
    emp_id: Uuid,
    input: ValidatedCreateEmployeePosition,
) -> Result<EmployeePositionDto, AppError> {
    let mut tx = pool.begin().await?;
    let pos_active: Option<bool> = sqlx::query_scalar(
        "SELECT is_active FROM positions WHERE id = $1 AND deleted_at IS NULL FOR SHARE",
    )
    .bind(input.position_id)
    .fetch_optional(&mut *tx)
    .await?;
    lock_employee(&mut tx, emp_id).await?;
    let active = pos_active.ok_or_else(|| AppError::not_found("Jabatan tidak ditemukan"))?;
    if !active {
        return Err(AppError::bad_request_code(
            "POSITION_INACTIVE",
            "Jabatan sudah tidak aktif dan tidak dapat ditugaskan",
        ));
    }
    if input.is_primary {
        clear_other_primary(&mut tx, emp_id, None).await?;
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO employee_positions (employee_id, position_id, hire_date, is_primary) \
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(emp_id)
    .bind(input.position_id)
    .bind(input.hire_date.to_sqlx())
    .bind(input.is_primary)
    .fetch_one(&mut *tx)
    .await
    .map_err(map_unique_error)?;
    let dto = fetch_link(&mut tx, id).await?;
    tx.commit().await?;
    Ok(dto)
}

pub(super) async fn update(
    pool: &PgPool,
    emp_id: Uuid,
    id: Uuid,
    input: ValidatedUpdateEmployeePosition,
) -> Result<EmployeePositionDto, AppError> {
    let mut tx = pool.begin().await?;
    lock_employee(&mut tx, emp_id).await?;
    if input.is_primary == Some(true) {
        clear_other_primary(&mut tx, emp_id, Some(id)).await?;
    }
    let updated: Option<Uuid> = sqlx::query_scalar(
        "UPDATE employee_positions \
         SET hire_date = COALESCE($3, hire_date), is_primary = COALESCE($4, is_primary) \
         WHERE id = $1 AND employee_id = $2 AND deleted_at IS NULL RETURNING id",
    )
    .bind(id)
    .bind(emp_id)
    .bind(input.hire_date.map(ToSqlx::to_sqlx))
    .bind(input.is_primary)
    .fetch_optional(&mut *tx)
    .await?;
    if updated.is_none() {
        return Err(AppError::not_found("Penugasan jabatan tidak ditemukan"));
    }
    let dto = fetch_link(&mut tx, id).await?;
    tx.commit().await?;
    Ok(dto)
}

pub(super) async fn soft_delete(pool: &PgPool, emp_id: Uuid, id: Uuid) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    lock_employee(&mut tx, emp_id).await?;
    let affected = sqlx::query(
        "UPDATE employee_positions SET deleted_at = now() \
         WHERE id = $1 AND employee_id = $2 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(emp_id)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if affected == 0 {
        return Err(AppError::not_found("Penugasan jabatan tidak ditemukan"));
    }
    tx.commit().await?;
    Ok(())
}
