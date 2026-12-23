use jiff::civil::Date;
use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::super::SalaryAssignmentComponentDto;
use super::queries::{AssignmentRecord, AssignmentRow, parse_component_meta};
use crate::modules::payroll::domain::validate_assignment_value;
use crate::modules::payroll::error::PayrollHttpError;

pub(in super::super) struct InsertAssignmentParams {
    pub user_id: Uuid,
    pub component_id: Uuid,
    pub amount: Option<i64>,
    pub rate: Option<i64>,
    pub effective_from: Date,
    pub day_before: Date,
    pub created_by: Uuid,
}

#[derive(FromRow)]
struct ComponentRefRow {
    id: Uuid,
    code: String,
    name: String,
    #[sqlx(rename = "type")]
    comp_type: String,
    driver: Option<String>,
}

#[derive(FromRow)]
struct InsertedRow {
    id: Uuid,
    user_id: Uuid,
    component_id: Uuid,
    amount: Option<i64>,
    rate: Option<i64>,
    effective_from: jiff_sqlx::Date,
    effective_to: Option<jiff_sqlx::Date>,
    created_by: Uuid,
}

async fn lock_active_component(
    tx: &mut Transaction<'_, Postgres>,
    component_id: Uuid,
) -> Result<SalaryAssignmentComponentDto, AppError> {
    let row: ComponentRefRow = sqlx::query_as(
        "SELECT id, code, name, type, driver \
         FROM salary_components \
         WHERE id = $1 AND deleted_at IS NULL AND is_active = true FOR SHARE",
    )
    .bind(component_id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or_else(|| AppError::not_found("Komponen gaji tidak ditemukan"))?;
    let (comp_type, driver) = parse_component_meta(&row.comp_type, row.driver.as_deref())?;
    Ok(SalaryAssignmentComponentDto {
        id: row.id,
        code: row.code,
        name: row.name,
        comp_type,
        driver,
    })
}

async fn lock_and_close_open_rows(
    tx: &mut Transaction<'_, Postgres>,
    params: &InsertAssignmentParams,
) -> Result<(), AppError> {
    let lock_key = format!("salary-assign:{}:{}", params.user_id, params.component_id);
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(&lock_key)
        .execute(&mut **tx)
        .await?;
    sqlx::query(
        "UPDATE salary_assignments \
         SET effective_to = $3, updated_at = now() \
         WHERE user_id = $1 AND component_id = $2 \
           AND deleted_at IS NULL AND effective_to IS NULL AND effective_from < $4",
    )
    .bind(params.user_id)
    .bind(params.component_id)
    .bind(params.day_before.to_sqlx())
    .bind(params.effective_from.to_sqlx())
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(in super::super) async fn insert(
    pool: &PgPool,
    params: InsertAssignmentParams,
) -> Result<AssignmentRecord, PayrollHttpError> {
    let mut tx = pool.begin().await?;
    let component = lock_active_component(&mut tx, params.component_id).await?;
    validate_assignment_value(component.driver.is_some(), params.amount, params.rate)?;
    lock_and_close_open_rows(&mut tx, &params).await?;
    let row: InsertedRow = sqlx::query_as(
        "INSERT INTO salary_assignments \
             (user_id, component_id, amount, rate, effective_from, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6) \
         RETURNING id, user_id, component_id, amount, rate, effective_from, effective_to, created_by",
    )
    .bind(params.user_id)
    .bind(params.component_id)
    .bind(params.amount)
    .bind(params.rate)
    .bind(params.effective_from.to_sqlx())
    .bind(params.created_by)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(AssignmentRecord {
        id: row.id,
        user_id: row.user_id,
        component_id: row.component_id,
        amount: row.amount,
        rate: row.rate,
        effective_from: row.effective_from.to_jiff(),
        effective_to: row.effective_to.map(jiff_sqlx::Date::to_jiff),
        created_by: row.created_by,
        component,
    })
}

pub(in super::super) async fn soft_delete(
    pool: &PgPool,
    id: Uuid,
) -> Result<AssignmentRecord, AppError> {
    let row: Option<AssignmentRow> = sqlx::query_as(
        "WITH deleted AS ( \
             UPDATE salary_assignments \
             SET deleted_at = now(), updated_at = now() \
             WHERE id = $1 AND deleted_at IS NULL \
             RETURNING id, user_id, component_id, amount, rate, \
                       effective_from, effective_to, created_by \
         ) \
         SELECT d.id, d.user_id, d.component_id, d.amount, d.rate, \
                d.effective_from, d.effective_to, d.created_by, \
                c.code AS component_code, c.name AS component_name, \
                c.type AS component_type, c.driver AS component_driver \
         FROM deleted d \
         JOIN salary_components c ON c.id = d.component_id",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.ok_or_else(|| AppError::not_found("Penetapan gaji tidak ditemukan"))?
        .try_into()
}
