use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::SalaryComponentDto;
use crate::modules::payroll::domain::{
    AttendanceDriver, SalaryComponentType, validate_component_driver,
};
use crate::modules::payroll::error::PayrollHttpError;

const SELECT_COLS: &str = "id, code, name, type, driver, is_active";

#[derive(FromRow)]
struct ComponentRow {
    id: Uuid,
    code: String,
    name: String,
    #[sqlx(rename = "type")]
    comp_type: String,
    driver: Option<String>,
    is_active: bool,
}

impl TryFrom<ComponentRow> for SalaryComponentDto {
    type Error = AppError;

    fn try_from(row: ComponentRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            code: row.code,
            name: row.name,
            comp_type: SalaryComponentType::parse_db(&row.comp_type)?,
            driver: row
                .driver
                .as_deref()
                .map(AttendanceDriver::parse_db)
                .transpose()?,
            is_active: row.is_active,
        })
    }
}

pub(super) struct ComponentUpdateParams {
    pub code: Option<String>,
    pub name: Option<String>,
    pub comp_type: Option<SalaryComponentType>,
    pub driver: PatchField<AttendanceDriver>,
    pub is_active: Option<bool>,
}

fn map_unique_code_error(err: sqlx::Error, code: &str) -> PayrollHttpError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
    {
        return AppError::conflict(
            "COMPONENT_CODE_EXISTS",
            format!("Kode \"{code}\" sudah digunakan."),
        )
        .into();
    }
    PayrollHttpError::from(err)
}

async fn count_active_assignments(
    tx: &mut Transaction<'_, Postgres>,
    component_id: Uuid,
) -> Result<i64, AppError> {
    let sql =
        "SELECT COUNT(*) FROM salary_assignments WHERE component_id = $1 AND deleted_at IS NULL";
    Ok(sqlx::query_scalar(sql)
        .bind(component_id)
        .fetch_one(&mut **tx)
        .await?)
}

fn merge_component(
    existing: &SalaryComponentDto,
    params: ComponentUpdateParams,
) -> Result<SalaryComponentDto, PayrollHttpError> {
    let comp_type = params.comp_type.unwrap_or(existing.comp_type);
    let driver = match params.driver {
        PatchField::Unchanged => existing.driver,
        PatchField::Clear => None,
        PatchField::Set(next) => Some(next),
    };
    validate_component_driver(comp_type, driver)?;
    Ok(SalaryComponentDto {
        id: existing.id,
        code: params.code.unwrap_or_else(|| existing.code.clone()),
        name: params.name.unwrap_or_else(|| existing.name.clone()),
        comp_type,
        driver,
        is_active: params.is_active.unwrap_or(existing.is_active),
    })
}

pub(super) async fn list(
    pool: &PgPool,
    include_inactive: bool,
) -> Result<Vec<SalaryComponentDto>, AppError> {
    let sql = format!(
        "SELECT {SELECT_COLS} FROM salary_components \
         WHERE deleted_at IS NULL AND ($1::bool OR is_active = true) \
         ORDER BY CASE type WHEN 'BASE' THEN 1 WHEN 'ALLOWANCE' THEN 2 \
         WHEN 'ATTENDANCE_DRIVEN' THEN 3 WHEN 'DEDUCTION' THEN 4 ELSE 5 END, name ASC, id ASC"
    );
    let rows: Vec<ComponentRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(include_inactive)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(SalaryComponentDto::try_from).collect()
}

pub(super) async fn insert(
    pool: &PgPool,
    code: &str,
    name: &str,
    comp_type: SalaryComponentType,
    driver: Option<AttendanceDriver>,
) -> Result<SalaryComponentDto, PayrollHttpError> {
    let sql = format!(
        "INSERT INTO salary_components (code, name, type, driver) \
         VALUES ($1, $2, $3, $4) RETURNING {SELECT_COLS}"
    );
    let row: ComponentRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(code)
        .bind(name)
        .bind(comp_type.as_str())
        .bind(driver.map(AttendanceDriver::as_str))
        .fetch_one(pool)
        .await
        .map_err(|err| map_unique_code_error(err, code))?;
    Ok(SalaryComponentDto::try_from(row)?)
}

pub(super) async fn update(
    pool: &PgPool,
    id: Uuid,
    params: ComponentUpdateParams,
) -> Result<SalaryComponentDto, PayrollHttpError> {
    let mut tx = pool.begin().await?;
    let lock_sql = sqlx::AssertSqlSafe(format!(
        "SELECT {SELECT_COLS} FROM salary_components WHERE id = $1 AND deleted_at IS NULL FOR UPDATE"
    ));
    let existing_row: Option<ComponentRow> = sqlx::query_as(lock_sql)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
    let existing: SalaryComponentDto = existing_row
        .ok_or_else(|| AppError::not_found("Komponen gaji tidak ditemukan"))?
        .try_into()?;
    let merged = merge_component(&existing, params)?;
    if existing.driver.is_some() != merged.driver.is_some() {
        let assigned = count_active_assignments(&mut tx, id).await?;
        if assigned > 0 {
            return Err(AppError::conflict(
                "COMPONENT_MODE_LOCKED",
                format!("Komponen ini dipakai pada {assigned} penetapan gaji aktif sehingga tidak dapat diubah antara nominal tetap dan berbasis kehadiran."),
            )
            .into());
        }
    }
    let upd_sql = format!(
        "UPDATE salary_components \
         SET code = $2, name = $3, type = $4, driver = $5, is_active = $6, updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL RETURNING {SELECT_COLS}"
    );
    let updated: ComponentRow = sqlx::query_as(sqlx::AssertSqlSafe(upd_sql))
        .bind(id)
        .bind(&merged.code)
        .bind(&merged.name)
        .bind(merged.comp_type.as_str())
        .bind(merged.driver.map(AttendanceDriver::as_str))
        .bind(merged.is_active)
        .fetch_one(&mut *tx)
        .await
        .map_err(|err| map_unique_code_error(err, &merged.code))?;
    tx.commit().await?;
    Ok(SalaryComponentDto::try_from(updated)?)
}

pub(super) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<SalaryComponentDto, AppError> {
    let mut tx = pool.begin().await?;
    let locked: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM salary_components WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    if locked.is_none() {
        return Err(AppError::not_found("Komponen gaji tidak ditemukan"));
    }
    let assigned = count_active_assignments(&mut tx, id).await?;
    if assigned > 0 {
        return Err(AppError::conflict(
            "COMPONENT_IN_USE",
            format!("Komponen ini masih dipakai pada {assigned} penetapan gaji. Nonaktifkan saja."),
        ));
    }
    let del_sql = format!(
        "UPDATE salary_components SET deleted_at = now(), is_active = false, updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL RETURNING {SELECT_COLS}"
    );
    let deleted: ComponentRow = sqlx::query_as(sqlx::AssertSqlSafe(del_sql))
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    SalaryComponentDto::try_from(deleted)
}
