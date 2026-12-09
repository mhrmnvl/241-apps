use chrono::NaiveDate;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::graduations::domain::graduation_date_to_utc;

pub(crate) struct GraduateRowParams<'a> {
    pub student_id: Uuid,
    pub academic_year_id: Uuid,
    pub graduation_date: Option<NaiveDate>,
    pub certificate_no: Option<&'a str>,
    pub note: Option<&'a str>,
}

pub(crate) fn map_graduation_db_err(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
    {
        return AppError::conflict(
            "DUPLICATE_GRADUATION",
            "Student already has a graduation record",
        );
    }
    AppError::from(err)
}

pub(crate) async fn ensure_student_exists(pool: &PgPool, student_id: Uuid) -> Result<(), AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM students WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(student_id)
    .fetch_one(pool)
    .await?;
    if !exists {
        return Err(AppError::not_found(format!(
            "Student {student_id} not found"
        )));
    }
    Ok(())
}

pub(crate) async fn ensure_student_exists_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    student_id: Uuid,
) -> Result<(), AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM students WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(student_id)
    .fetch_one(&mut **tx)
    .await?;
    if !exists {
        return Err(AppError::not_found(format!(
            "Student {student_id} not found"
        )));
    }
    Ok(())
}

pub(crate) async fn has_live_graduation_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    student_id: Uuid,
) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS( \
           SELECT 1 FROM student_graduations WHERE student_id = $1 AND deleted_at IS NULL \
         )",
    )
    .bind(student_id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(exists)
}

pub(crate) async fn graduate_student_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: &GraduateRowParams<'_>,
) -> Result<Uuid, AppError> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO student_graduations \
           (student_id, academic_year_id, graduation_date, certificate_no, note) \
         VALUES ($1, $2, $3, $4, $5) \
         RETURNING id",
    )
    .bind(params.student_id)
    .bind(params.academic_year_id)
    .bind(params.graduation_date)
    .bind(params.certificate_no)
    .bind(params.note)
    .fetch_one(&mut **tx)
    .await
    .map_err(map_graduation_db_err)?;

    mark_student_graduated_in_tx(tx, params.student_id, params.graduation_date).await?;
    Ok(id)
}

pub(crate) async fn graduate_student_if_absent_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: &GraduateRowParams<'_>,
) -> Result<bool, AppError> {
    let inserted: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO student_graduations \
           (student_id, academic_year_id, graduation_date, certificate_no, note) \
         VALUES ($1, $2, $3, $4, $5) \
         ON CONFLICT (student_id) DO NOTHING \
         RETURNING id",
    )
    .bind(params.student_id)
    .bind(params.academic_year_id)
    .bind(params.graduation_date)
    .bind(params.certificate_no)
    .bind(params.note)
    .fetch_optional(&mut **tx)
    .await?;

    if inserted.is_none() {
        return Ok(false);
    }

    mark_student_graduated_in_tx(tx, params.student_id, params.graduation_date).await?;
    Ok(true)
}

async fn mark_student_graduated_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    student_id: Uuid,
    graduation_date: Option<NaiveDate>,
) -> Result<(), AppError> {
    sqlx::query("UPDATE students SET status = 'GRADUATED' WHERE id = $1 AND deleted_at IS NULL")
        .bind(student_id)
        .execute(&mut **tx)
        .await?;

    let ended_at = graduation_date_to_utc(graduation_date);
    sqlx::query(
        "UPDATE student_enrollments \
         SET status = 'GRADUATED', ended_at = COALESCE($2, now()) \
         WHERE student_id = $1 AND status = 'ACTIVE' AND deleted_at IS NULL",
    )
    .bind(student_id)
    .bind(ended_at)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) fn patch_copy_parts<T: Copy>(field: &PatchField<T>) -> (bool, Option<T>) {
    match field {
        PatchField::Unchanged => (false, None),
        PatchField::Clear => (true, None),
        PatchField::Set(value) => (true, Some(*value)),
    }
}

pub(crate) fn patch_str_parts(field: &PatchField<String>) -> (bool, Option<&str>) {
    match field {
        PatchField::Unchanged => (false, None),
        PatchField::Clear => (true, None),
        PatchField::Set(value) => (true, Some(value.as_str())),
    }
}
