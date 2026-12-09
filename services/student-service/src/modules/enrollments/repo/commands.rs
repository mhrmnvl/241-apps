use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::EnrollmentRow;
use crate::modules::enrollments::domain::{EnrollmentStatus, ValidatedUpdateEnrollment};

pub(crate) async fn insert_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    student_id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<Uuid, AppError> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) \
         VALUES ($1, $2, $3, 'ACTIVE') \
         RETURNING id",
    )
    .bind(student_id)
    .bind(classroom_id)
    .bind(semester_id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(id)
}

pub(crate) async fn insert_if_absent_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    student_id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<bool, AppError> {
    let inserted: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) \
         VALUES ($1, $2, $3, 'ACTIVE') \
         ON CONFLICT (student_id, semester_id) WHERE deleted_at IS NULL DO NOTHING \
         RETURNING id",
    )
    .bind(student_id)
    .bind(classroom_id)
    .bind(semester_id)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(inserted.is_some())
}

pub(crate) async fn restore_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    classroom_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    let restored: Option<Uuid> = sqlx::query_scalar(
        "UPDATE student_enrollments \
         SET classroom_id = $2, deleted_at = NULL, status = 'ACTIVE' \
         WHERE id = $1 AND deleted_at IS NOT NULL \
         RETURNING id",
    )
    .bind(id)
    .bind(classroom_id)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(restored)
}

pub(crate) async fn update_enrollment(
    pool: &PgPool,
    id: Uuid,
    input: &ValidatedUpdateEnrollment,
) -> Result<Option<EnrollmentRow>, AppError> {
    let (ended_at_changed, ended_at_val) = match &input.ended_at {
        PatchField::Unchanged => (false, None),
        PatchField::Clear => (true, None),
        PatchField::Set(value) => (true, Some(*value)),
    };
    let (note_changed, note_val) = match &input.note {
        PatchField::Unchanged => (false, None),
        PatchField::Clear => (true, None),
        PatchField::Set(value) => (true, Some(value.as_str())),
    };
    let status = input.status.map(EnrollmentStatus::as_str);

    let row = sqlx::query_as::<_, EnrollmentRow>(
        "WITH updated AS ( \
           UPDATE student_enrollments \
           SET classroom_id = COALESCE($2, classroom_id), \
               semester_id = COALESCE($3, semester_id), \
               status = COALESCE($4, status), \
               ended_at = CASE WHEN $5 THEN $6 ELSE ended_at END, \
               note = CASE WHEN $7 THEN $8 ELSE note END \
           WHERE id = $1 AND deleted_at IS NULL \
           RETURNING * \
         ) \
         SELECT u.id, u.student_id, u.classroom_id, u.semester_id, u.status, \
                u.enrolled_at, u.ended_at, u.note, \
                s.user_id AS student_user_id, s.nis AS student_nis, s.nisn AS student_nisn \
         FROM updated u \
         JOIN students s ON s.id = u.student_id",
    )
    .bind(id)
    .bind(input.classroom_id)
    .bind(input.semester_id)
    .bind(status)
    .bind(ended_at_changed)
    .bind(ended_at_val)
    .bind(note_changed)
    .bind(note_val)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub(crate) async fn transfer_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    target_classroom_id: Uuid,
    note: Option<&str>,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE student_enrollments \
         SET classroom_id = $2, note = COALESCE($3, note) \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(target_classroom_id)
    .bind(note)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn drop_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    student_id: Uuid,
    note: Option<&str>,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE student_enrollments \
         SET status = 'DROPPED', ended_at = now(), note = COALESCE($2, note) \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(note)
    .execute(&mut **tx)
    .await?;

    sqlx::query(
        "UPDATE students \
         SET status = 'DROPPED' \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(student_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let deleted: Option<Uuid> = sqlx::query_scalar(
        "UPDATE student_enrollments \
         SET deleted_at = now() \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING id",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(deleted.is_some())
}
