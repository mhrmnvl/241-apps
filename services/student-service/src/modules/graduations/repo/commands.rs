use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::GraduationRow;
use super::steps::{
    GraduateRowParams, ensure_student_exists_in_tx, graduate_student_in_tx,
    has_live_graduation_in_tx, map_graduation_db_err,
};
use crate::modules::graduations::domain::{
    BulkGraduationResultDto, ValidatedBulkGraduate, ValidatedCreateGraduation,
    ValidatedUpdateGraduation,
};

pub(crate) async fn create_graduation(
    pool: &PgPool,
    input: &ValidatedCreateGraduation,
) -> Result<GraduationRow, AppError> {
    let mut tx = pool.begin().await?;
    ensure_student_exists_in_tx(&mut tx, input.student_id).await?;
    if has_live_graduation_in_tx(&mut tx, input.student_id).await? {
        return Err(AppError::conflict(
            "DUPLICATE_GRADUATION",
            "Student already has a graduation record",
        ));
    }
    let id = graduate_student_in_tx(
        &mut tx,
        &GraduateRowParams {
            student_id: input.student_id,
            academic_year_id: input.academic_year_id,
            graduation_date: input.graduation_date,
            certificate_no: input.certificate_no.as_deref(),
            note: input.note.as_deref(),
        },
    )
    .await?;
    let row = fetch_graduation_in_tx(&mut tx, id).await?;
    tx.commit().await?;
    Ok(row)
}

pub(crate) async fn bulk_graduate(
    pool: &PgPool,
    academic_year_id: Uuid,
    input: &ValidatedBulkGraduate,
) -> Result<BulkGraduationResultDto, AppError> {
    let mut tx = pool.begin().await?;
    let mut graduated = 0usize;
    let mut skipped = 0usize;
    let mut held = 0usize;

    for student in &input.students {
        if has_live_graduation_in_tx(&mut tx, student.student_id).await? {
            skipped += 1;
            continue;
        }
        ensure_student_exists_in_tx(&mut tx, student.student_id).await?;
        graduate_student_in_tx(
            &mut tx,
            &GraduateRowParams {
                student_id: student.student_id,
                academic_year_id,
                graduation_date: input.graduation_date,
                certificate_no: student.certificate_no.as_deref(),
                note: student.note.as_deref(),
            },
        )
        .await?;
        graduated += 1;
    }

    for hold in &input.held {
        upsert_hold_in_tx(&mut tx, hold.student_id, academic_year_id, &hold.reason).await?;
        held += 1;
    }

    tx.commit().await?;
    Ok(BulkGraduationResultDto {
        graduated,
        skipped,
        held,
    })
}

pub(crate) async fn update_graduation(
    pool: &PgPool,
    id: Uuid,
    input: &ValidatedUpdateGraduation,
) -> Result<Option<GraduationRow>, AppError> {
    if let Some(student_id) = input.student_id {
        ensure_student_exists(pool, student_id).await?;
    }

    let (date_changed, date_val) = patch_copy_parts(&input.graduation_date);
    let (cert_changed, cert_val) = patch_str_parts(&input.certificate_no);
    let (note_changed, note_val) = patch_str_parts(&input.note);

    let row = sqlx::query_as::<_, GraduationRow>(
        "WITH updated AS ( \
           UPDATE student_graduations \
           SET student_id = COALESCE($2, student_id), \
               academic_year_id = COALESCE($3, academic_year_id), \
               graduation_date = CASE WHEN $4 THEN $5 ELSE graduation_date END, \
               certificate_no = CASE WHEN $6 THEN $7 ELSE certificate_no END, \
               note = CASE WHEN $8 THEN $9 ELSE note END, \
               updated_at = now() \
           WHERE id = $1 AND deleted_at IS NULL \
           RETURNING * \
         ) \
         SELECT u.id, u.student_id, u.academic_year_id, u.graduation_date, \
                u.certificate_no, u.note, u.created_at, u.updated_at, \
                s.user_id AS student_user_id, s.nis AS student_nis, s.nisn AS student_nisn \
         FROM updated u \
         JOIN students s ON s.id = u.student_id",
    )
    .bind(id)
    .bind(input.student_id)
    .bind(input.academic_year_id)
    .bind(date_changed)
    .bind(date_val)
    .bind(cert_changed)
    .bind(cert_val)
    .bind(note_changed)
    .bind(note_val)
    .fetch_optional(pool)
    .await
    .map_err(map_graduation_db_err)?;

    Ok(row)
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let deleted: Option<Uuid> = sqlx::query_scalar(
        "UPDATE student_graduations \
         SET deleted_at = now(), updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING id",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(deleted.is_some())
}

async fn fetch_graduation_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<GraduationRow, AppError> {
    let row = sqlx::query_as::<_, GraduationRow>(
        "SELECT g.id, g.student_id, g.academic_year_id, g.graduation_date, \
                g.certificate_no, g.note, g.created_at, g.updated_at, \
                s.user_id AS student_user_id, s.nis AS student_nis, s.nisn AS student_nisn \
         FROM student_graduations g \
         JOIN students s ON s.id = g.student_id \
         WHERE g.id = $1",
    )
    .bind(id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(row)
}

async fn upsert_hold_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    student_id: Uuid,
    academic_year_id: Uuid,
    reason: &str,
) -> Result<(), AppError> {
    ensure_student_exists_in_tx(tx, student_id).await?;
    sqlx::query(
        "INSERT INTO student_graduation_holds (student_id, academic_year_id, reason) \
         VALUES ($1, $2, $3) \
         ON CONFLICT (student_id, academic_year_id) \
         DO UPDATE SET reason = EXCLUDED.reason, decided_at = now(), updated_at = now()",
    )
    .bind(student_id)
    .bind(academic_year_id)
    .bind(reason)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn ensure_student_exists(pool: &PgPool, student_id: Uuid) -> Result<(), AppError> {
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

fn patch_copy_parts<T: Copy>(field: &PatchField<T>) -> (bool, Option<T>) {
    match field {
        PatchField::Unchanged => (false, None),
        PatchField::Clear => (true, None),
        PatchField::Set(value) => (true, Some(*value)),
    }
}

fn patch_str_parts(field: &PatchField<String>) -> (bool, Option<&str>) {
    match field {
        PatchField::Unchanged => (false, None),
        PatchField::Clear => (true, None),
        PatchField::Set(value) => (true, Some(value.as_str())),
    }
}
