use jiff::civil::Date;
use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{EmployeeRecord, ValidatedUpdateEmployee};
use super::{BASE_SELECT, EmployeeBaseRow, fetch_active_positions, into_record};

pub(in crate::modules::employees) struct InsertEmployeeParams<'a> {
    pub user_id: Uuid,
    pub nip: Option<&'a str>,
    pub nuptk: Option<&'a str>,
    pub employment_type_id: Uuid,
    pub position_id: Option<Uuid>,
    pub hire_date: Date,
}

fn map_unique_error(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
    {
        return match db_err.constraint() {
            Some("employees_nip_active_key") => {
                AppError::conflict("EMPLOYEE_NIP_EXISTS", "NIP sudah terdaftar")
            }
            Some("employees_nuptk_active_key") => {
                AppError::conflict("EMPLOYEE_NUPTK_EXISTS", "NUPTK sudah terdaftar")
            }
            Some("employees_user_id_key") => {
                AppError::conflict("EMPLOYEE_USER_EXISTS", "Akun pegawai sudah terdaftar")
            }
            _ => AppError::conflict("EMPLOYEE_CONFLICT", "Data pegawai sudah terdaftar"),
        };
    }
    AppError::from(err)
}

async fn lock_employment_type(
    tx: &mut Transaction<'_, Postgres>,
    employment_type_id: Uuid,
) -> Result<(), AppError> {
    let found: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM employment_types WHERE id = $1 AND deleted_at IS NULL FOR SHARE",
    )
    .bind(employment_type_id)
    .fetch_optional(&mut **tx)
    .await?;
    if found.is_none() {
        return Err(AppError::not_found("Jenis kepegawaian tidak ditemukan"));
    }
    Ok(())
}

async fn lock_active_position(
    tx: &mut Transaction<'_, Postgres>,
    position_id: Uuid,
) -> Result<(), AppError> {
    let active: Option<bool> = sqlx::query_scalar(
        "SELECT is_active FROM positions WHERE id = $1 AND deleted_at IS NULL FOR SHARE",
    )
    .bind(position_id)
    .fetch_optional(&mut **tx)
    .await?;
    match active {
        None => Err(AppError::not_found("Jabatan tidak ditemukan")),
        Some(false) => Err(AppError::bad_request_code(
            "POSITION_INACTIVE",
            "Jabatan sudah tidak aktif dan tidak dapat ditugaskan",
        )),
        Some(true) => Ok(()),
    }
}

async fn fetch_record_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<EmployeeRecord, AppError> {
    let sql = format!("{BASE_SELECT} WHERE e.id = $1 AND e.deleted_at IS NULL");
    let base: EmployeeBaseRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_one(&mut **tx)
        .await?;
    let mut positions = fetch_active_positions(&mut **tx, &[base.id], false).await?;
    let pos = positions.remove(&base.id).unwrap_or_default();
    Ok(into_record(base, pos))
}

pub(in crate::modules::employees) async fn insert_with_optional_position(
    pool: &PgPool,
    params: InsertEmployeeParams<'_>,
) -> Result<EmployeeRecord, AppError> {
    let mut tx = pool.begin().await?;
    lock_employment_type(&mut tx, params.employment_type_id).await?;
    if let Some(pos_id) = params.position_id {
        lock_active_position(&mut tx, pos_id).await?;
    }
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO employees (user_id, nip, nuptk, employment_type_id)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(params.user_id)
    .bind(params.nip)
    .bind(params.nuptk)
    .bind(params.employment_type_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(map_unique_error)?;
    if let Some(pos_id) = params.position_id {
        sqlx::query(
            "INSERT INTO employee_positions (employee_id, position_id, hire_date, is_primary)
             VALUES ($1, $2, $3, true)",
        )
        .bind(id)
        .bind(pos_id)
        .bind(params.hire_date.to_sqlx())
        .execute(&mut *tx)
        .await?;
    }
    let record = fetch_record_in_tx(&mut tx, id).await?;
    tx.commit().await?;
    Ok(record)
}

pub(in crate::modules::employees) async fn update(
    pool: &PgPool,
    id: Uuid,
    validated: &ValidatedUpdateEmployee,
) -> Result<EmployeeRecord, AppError> {
    let mut tx = pool.begin().await?;
    if let Some(et_id) = validated.employment_type_id {
        lock_employment_type(&mut tx, et_id).await?;
    }
    let updated_id: Option<Uuid> = sqlx::query_scalar(
        "UPDATE employees
         SET nip = CASE WHEN $2 THEN $3 ELSE nip END,
             nuptk = CASE WHEN $4 THEN $5 ELSE nuptk END,
             employment_type_id = COALESCE($6, employment_type_id)
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id",
    )
    .bind(id)
    .bind(validated.nip.is_changed())
    .bind(validated.nip.value().map(String::as_str))
    .bind(validated.nuptk.is_changed())
    .bind(validated.nuptk.value().map(String::as_str))
    .bind(validated.employment_type_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(map_unique_error)?;
    if updated_id.is_none() {
        return Err(AppError::not_found("Pegawai tidak ditemukan"));
    }
    let record = fetch_record_in_tx(&mut tx, id).await?;
    tx.commit().await?;
    Ok(record)
}

pub(in crate::modules::employees) async fn soft_delete(
    pool: &PgPool,
    id: Uuid,
) -> Result<Uuid, AppError> {
    let user_id: Option<Uuid> = sqlx::query_scalar(
        "UPDATE employees SET deleted_at = now()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING user_id",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    user_id.ok_or_else(|| AppError::not_found("Pegawai tidak ditemukan"))
}

pub(in crate::modules::employees) async fn restore_soft_deleted(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), AppError> {
    sqlx::query("UPDATE employees SET deleted_at = NULL WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
