use jiff_sqlx::ToSqlx;
use service_kit::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{
    EmployeePositionDto, ValidatedCreateEmployeePosition, ValidatedUpdateEmployeePosition,
};
use super::queries::fetch_link;

fn map_unique_error(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
    {
        return AppError::conflict("EMPLOYEE_POSITION_EXISTS");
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
        .ok_or_else(|| AppError::not_found("EMPLOYEE_NOT_FOUND"))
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

async fn end_link(
    tx: &mut Transaction<'_, Postgres>,
    emp_id: Uuid,
    id: Uuid,
) -> Result<(), AppError> {
    let affected = sqlx::query(
        "UPDATE employee_positions SET deleted_at = now() \
         WHERE id = $1 AND employee_id = $2 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(emp_id)
    .execute(&mut **tx)
    .await?
    .rows_affected();
    if affected == 0 {
        return Err(AppError::not_found("EMPLOYEE_POSITION_NOT_FOUND"));
    }
    Ok(())
}

pub(in crate::modules::employee_positions) async fn insert(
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
    let active = pos_active.ok_or_else(|| AppError::not_found("POSITION_NOT_FOUND"))?;
    if !active {
        return Err(AppError::bad_request("POSITION_INACTIVE"));
    }
    if let Some(old_id) = input.replaces_id {
        end_link(&mut tx, emp_id, old_id).await?;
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

pub(in crate::modules::employee_positions) async fn update(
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
        return Err(AppError::not_found("EMPLOYEE_POSITION_NOT_FOUND"));
    }
    let dto = fetch_link(&mut tx, id).await?;
    tx.commit().await?;
    Ok(dto)
}

pub(in crate::modules::employee_positions) async fn soft_delete(
    pool: &PgPool,
    emp_id: Uuid,
    id: Uuid,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    lock_employee(&mut tx, emp_id).await?;
    end_link(&mut tx, emp_id, id).await?;
    tx.commit().await?;
    Ok(())
}
