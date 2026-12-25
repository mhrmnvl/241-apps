use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::graduations::domain::graduation_date_to_utc;

pub(crate) struct GraduateRowParams<'a> {
    pub student_id: Uuid,
    pub academic_year_id: Uuid,
    pub graduation_date: Option<Date>,
    pub certificate_no: Option<&'a str>,
    pub note: Option<&'a str>,
}

pub(crate) fn map_graduation_db_err(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
    {
        return AppError::conflict("DUPLICATE_GRADUATION");
    }
    AppError::from(err)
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
        return Err(AppError::not_found("STUDENT_NOT_FOUND"));
    }
    Ok(())
}

pub(crate) async fn graduate_student_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: &GraduateRowParams<'_>,
) -> Result<Option<Uuid>, AppError> {
    let graduation: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO student_graduations \
           (student_id, academic_year_id, graduation_date, certificate_no, note) \
         VALUES ($1, $2, $3, $4, $5) \
         ON CONFLICT (student_id) DO UPDATE \
         SET academic_year_id = EXCLUDED.academic_year_id, \
             graduation_date = EXCLUDED.graduation_date, \
             certificate_no = EXCLUDED.certificate_no, note = EXCLUDED.note, \
             created_at = now(), updated_at = now(), deleted_at = NULL \
         WHERE student_graduations.deleted_at IS NOT NULL \
         RETURNING id",
    )
    .bind(params.student_id)
    .bind(params.academic_year_id)
    .bind(params.graduation_date.map(jiff_sqlx::Date::from))
    .bind(params.certificate_no)
    .bind(params.note)
    .fetch_optional(&mut **tx)
    .await?;

    if graduation.is_some() {
        mark_student_graduated_in_tx(tx, params.student_id, params.graduation_date).await?;
    }
    Ok(graduation)
}

async fn mark_student_graduated_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    student_id: Uuid,
    graduation_date: Option<Date>,
) -> Result<(), AppError> {
    let ended_at = graduation_date_to_utc(graduation_date);
    sqlx::query(
        "UPDATE student_enrollments \
         SET status = 'GRADUATED', ended_at = COALESCE($2, now()) \
         WHERE student_id = $1 AND status = 'ACTIVE' AND deleted_at IS NULL",
    )
    .bind(student_id)
    .bind(ended_at.map(jiff_sqlx::Timestamp::from))
    .execute(&mut **tx)
    .await?;

    sqlx::query("UPDATE students SET status = 'GRADUATED' WHERE id = $1 AND deleted_at IS NULL")
        .bind(student_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub(crate) async fn reactivate_student_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    student_id: Uuid,
) -> Result<(), AppError> {
    for restore in [
        "UPDATE student_enrollments SET status = 'ACTIVE', ended_at = NULL \
         WHERE student_id = $1 AND status = 'GRADUATED' AND deleted_at IS NULL",
        "UPDATE students SET status = 'ACTIVE' \
         WHERE id = $1 AND status = 'GRADUATED' AND deleted_at IS NULL",
    ] {
        sqlx::query(restore)
            .bind(student_id)
            .execute(&mut **tx)
            .await?;
    }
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
