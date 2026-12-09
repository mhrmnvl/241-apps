use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::{AcademicYearRow, acquire_active_period_lock};
use crate::modules::academic_years::domain::{AcademicYearDto, UpdateAcademicYearInput};

pub(crate) async fn insert_inactive(
    pool: &PgPool,
    name: &str,
    start_year: i32,
) -> Result<AcademicYearDto, AppError> {
    let row: AcademicYearRow = sqlx::query_as(
        "INSERT INTO academic_years (name, start_year, is_active)
         VALUES ($1, $2, false)
         RETURNING id, name, start_year, is_active",
    )
    .bind(name)
    .bind(start_year)
    .fetch_one(pool)
    .await?;
    Ok(AcademicYearDto::from(row))
}

pub(crate) async fn insert_active_tx(
    pool: &PgPool,
    name: &str,
    start_year: i32,
) -> Result<AcademicYearDto, AppError> {
    let mut tx = pool.begin().await?;
    acquire_active_period_lock(&mut tx).await?;
    sqlx::query(
        "UPDATE academic_years SET is_active = false WHERE is_active = true AND deleted_at IS NULL",
    )
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE semesters SET is_active = false WHERE is_active = true AND deleted_at IS NULL",
    )
    .execute(&mut *tx)
    .await?;
    let row: AcademicYearRow = sqlx::query_as(
        "INSERT INTO academic_years (name, start_year, is_active)
         VALUES ($1, $2, true)
         RETURNING id, name, start_year, is_active",
    )
    .bind(name)
    .bind(start_year)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(AcademicYearDto::from(row))
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &UpdateAcademicYearInput,
) -> Result<AcademicYearDto, AppError> {
    let row: Option<AcademicYearRow> = sqlx::query_as(
        "UPDATE academic_years
         SET name = COALESCE($2, name),
             start_year = COALESCE($3, start_year)
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id, name, start_year, is_active",
    )
    .bind(id)
    .bind(&input.name)
    .bind(input.start_year)
    .fetch_optional(pool)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("Tahun ajaran tidak ditemukan"))?;
    Ok(AcademicYearDto::from(row))
}
