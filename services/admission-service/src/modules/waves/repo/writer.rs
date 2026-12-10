use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::{WAVE_COLS, WaveDbRow, WaveRepoInput};
use crate::modules::waves::domain::WaveRow;

fn map_wave_write_err(err: sqlx::Error, code: &str) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
    {
        return AppError::conflict(
            "DUPLICATE_CODE",
            format!("Admission wave code '{code}' is already in use"),
        );
    }
    AppError::from(err)
}

pub(in crate::modules::waves) async fn create_wave(
    pool: &PgPool,
    input: &WaveRepoInput,
) -> Result<WaveRow, AppError> {
    let sql = format!(
        "INSERT INTO admission_waves \
            (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee, description, is_active) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) \
         RETURNING {WAVE_COLS}"
    );
    let row: WaveDbRow = sqlx::query_as(&sql)
        .bind(Uuid::new_v4())
        .bind(&input.name)
        .bind(&input.code)
        .bind(input.academic_year_id)
        .bind(input.start_date)
        .bind(input.end_date)
        .bind(input.quota)
        .bind(input.registration_fee)
        .bind(input.description.as_deref())
        .bind(input.is_active)
        .fetch_one(pool)
        .await
        .map_err(|err| map_wave_write_err(err, &input.code))?;
    Ok(WaveRow::from(row))
}

pub(in crate::modules::waves) async fn update_wave(
    pool: &PgPool,
    id: Uuid,
    input: &WaveRepoInput,
) -> Result<WaveRow, AppError> {
    let sql = format!(
        "UPDATE admission_waves \
         SET name = $2, code = $3, academic_year_id = $4, start_date = $5, end_date = $6, \
             quota = $7, registration_fee = $8, description = $9, is_active = $10, updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING {WAVE_COLS}"
    );
    let row: WaveDbRow = sqlx::query_as(&sql)
        .bind(id)
        .bind(&input.name)
        .bind(&input.code)
        .bind(input.academic_year_id)
        .bind(input.start_date)
        .bind(input.end_date)
        .bind(input.quota)
        .bind(input.registration_fee)
        .bind(input.description.as_deref())
        .bind(input.is_active)
        .fetch_one(pool)
        .await
        .map_err(|err| map_wave_write_err(err, &input.code))?;
    Ok(WaveRow::from(row))
}

pub(in crate::modules::waves) async fn soft_delete_wave(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), AppError> {
    let res = sqlx::query(
        "UPDATE admission_waves \
         SET deleted_at = NOW(), is_active = false, updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::not_found("Admission wave not found"));
    }
    Ok(())
}
