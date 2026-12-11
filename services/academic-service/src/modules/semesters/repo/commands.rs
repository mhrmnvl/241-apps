use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{acquire_active_period_lock, fetch_detail_in_tx};
use crate::modules::semesters::domain::{
    SemesterDto, ValidatedCreateSemester, ValidatedUpdateSemester,
};

#[derive(FromRow)]
struct ActivationTargetRow {
    is_active: bool,
    year_is_active: bool,
    year_alive: bool,
}

async fn ensure_year_active_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    academic_year_id: Uuid,
    inactive_msg: &str,
) -> Result<(), AppError> {
    let active: Option<bool> = sqlx::query_scalar(
        "SELECT is_active FROM academic_years WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(academic_year_id)
    .fetch_optional(&mut **tx)
    .await?;
    match active {
        None => Err(AppError::not_found("Tahun ajaran tidak ditemukan")),
        Some(false) => Err(AppError::bad_request(inactive_msg)),
        Some(true) => Ok(()),
    }
}

pub(crate) async fn insert_inactive(
    pool: &PgPool,
    input: &ValidatedCreateSemester,
) -> Result<SemesterDto, AppError> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO semesters (academic_year_id, type_id, start_date, end_date, is_active)
         VALUES ($1, $2, $3, $4, false) RETURNING id",
    )
    .bind(input.academic_year_id)
    .bind(input.type_id)
    .bind(input.start_date.map(ToSqlx::to_sqlx))
    .bind(input.end_date.map(ToSqlx::to_sqlx))
    .fetch_one(pool)
    .await?;
    super::queries::find_by_id(pool, id).await
}

pub(crate) async fn insert_active_tx(
    pool: &PgPool,
    input: &ValidatedCreateSemester,
) -> Result<SemesterDto, AppError> {
    let mut tx = pool.begin().await?;
    acquire_active_period_lock(&mut tx).await?;
    ensure_year_active_in_tx(
        &mut tx,
        input.academic_year_id,
        "Tidak dapat mengaktifkan semester pada tahun ajaran yang tidak aktif",
    )
    .await?;
    sqlx::query(
        "UPDATE semesters SET is_active = false WHERE is_active = true AND deleted_at IS NULL",
    )
    .execute(&mut *tx)
    .await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO semesters (academic_year_id, type_id, start_date, end_date, is_active)
         VALUES ($1, $2, $3, $4, true) RETURNING id",
    )
    .bind(input.academic_year_id)
    .bind(input.type_id)
    .bind(input.start_date.map(ToSqlx::to_sqlx))
    .bind(input.end_date.map(ToSqlx::to_sqlx))
    .fetch_one(&mut *tx)
    .await?;
    let dto = fetch_detail_in_tx(&mut tx, id).await?;
    tx.commit().await?;
    Ok(dto)
}

pub(crate) async fn update_tx(
    pool: &PgPool,
    id: Uuid,
    input: &ValidatedUpdateSemester,
    moving_year: bool,
) -> Result<SemesterDto, AppError> {
    let mut tx = pool.begin().await?;
    if moving_year && let Some(year_id) = input.academic_year_id {
        acquire_active_period_lock(&mut tx).await?;
        let is_active: Option<bool> = sqlx::query_scalar(
            "SELECT is_active FROM semesters WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
        if is_active.ok_or_else(|| AppError::not_found("Semester tidak ditemukan"))? {
            ensure_year_active_in_tx(
                &mut tx,
                year_id,
                "Semester aktif tidak dapat dipindahkan ke tahun ajaran yang tidak aktif",
            )
            .await?;
        }
    }
    let updated_id: Option<Uuid> = sqlx::query_scalar(
        "UPDATE semesters
         SET academic_year_id = COALESCE($2, academic_year_id),
             type_id = COALESCE($3, type_id),
             start_date = CASE WHEN $4 THEN $5 ELSE start_date END,
             end_date = CASE WHEN $6 THEN $7 ELSE end_date END
         WHERE id = $1 AND deleted_at IS NULL RETURNING id",
    )
    .bind(id)
    .bind(input.academic_year_id)
    .bind(input.type_id)
    .bind(input.start_date.is_changed())
    .bind(input.start_date.value().copied().map(ToSqlx::to_sqlx))
    .bind(input.end_date.is_changed())
    .bind(input.end_date.value().copied().map(ToSqlx::to_sqlx))
    .fetch_optional(&mut *tx)
    .await?;
    let updated_id = updated_id.ok_or_else(|| AppError::not_found("Semester tidak ditemukan"))?;
    let dto = fetch_detail_in_tx(&mut tx, updated_id).await?;
    tx.commit().await?;
    Ok(dto)
}

pub(crate) async fn activate_tx(pool: &PgPool, id: Uuid) -> Result<SemesterDto, AppError> {
    let mut tx = pool.begin().await?;
    acquire_active_period_lock(&mut tx).await?;
    let target: Option<ActivationTargetRow> = sqlx::query_as(
        "SELECT s.is_active, ay.is_active AS year_is_active, ay.deleted_at IS NULL AS year_alive
         FROM semesters s JOIN academic_years ay ON ay.id = s.academic_year_id
         WHERE s.id = $1 AND s.deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let target = target.ok_or_else(|| AppError::not_found("Semester tidak ditemukan"))?;
    if !target.is_active {
        if !target.year_alive || !target.year_is_active {
            return Err(AppError::bad_request(
                "Tidak dapat mengaktifkan semester pada tahun ajaran yang tidak aktif",
            ));
        }
        sqlx::query(
            "UPDATE semesters SET is_active = false
             WHERE is_active = true AND id <> $1 AND deleted_at IS NULL",
        )
        .bind(id)
        .execute(&mut *tx)
        .await?;
        sqlx::query("UPDATE semesters SET is_active = true WHERE id = $1 AND deleted_at IS NULL")
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    let dto = fetch_detail_in_tx(&mut tx, id).await?;
    tx.commit().await?;
    Ok(dto)
}

pub(crate) async fn deactivate_tx(pool: &PgPool, id: Uuid) -> Result<SemesterDto, AppError> {
    let mut tx = pool.begin().await?;
    acquire_active_period_lock(&mut tx).await?;
    let current = fetch_detail_in_tx(&mut tx, id).await?;
    if current.is_active {
        sqlx::query("UPDATE semesters SET is_active = false WHERE id = $1 AND deleted_at IS NULL")
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    let dto = fetch_detail_in_tx(&mut tx, id).await?;
    tx.commit().await?;
    Ok(dto)
}

pub(crate) async fn soft_delete_tx(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    acquire_active_period_lock(&mut tx).await?;
    let active: Option<bool> =
        sqlx::query_scalar("SELECT is_active FROM semesters WHERE id = $1 AND deleted_at IS NULL")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
    if active.ok_or_else(|| AppError::not_found("Semester tidak ditemukan"))? {
        return Err(AppError::bad_request(
            "Tidak dapat menghapus semester yang sedang aktif",
        ));
    }
    sqlx::query("UPDATE semesters SET deleted_at = now() WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}
