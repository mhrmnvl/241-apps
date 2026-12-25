use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::GraduationRow;
use super::steps::{
    GraduateRowParams, ensure_student_exists_in_tx, graduate_student_in_tx, map_graduation_db_err,
    patch_copy_parts, patch_str_parts, reactivate_student_in_tx,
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
    .await?
    .ok_or_else(|| AppError::conflict("DUPLICATE_GRADUATION"))?;
    let row = fetch_graduation_in_tx(&mut tx, id).await?;
    tx.commit().await?;
    Ok(row)
}

pub(crate) async fn bulk_graduate(
    pool: &PgPool,
    academic_year_id: Uuid,
    input: &ValidatedBulkGraduate,
) -> Result<BulkGraduationResultDto, AppError> {
    let mut students: Vec<_> = input.students.iter().collect();
    students.sort_by_key(|student| student.student_id);
    let mut holds: Vec<_> = input.held.iter().collect();
    holds.sort_by_key(|hold| hold.student_id);

    let mut tx = pool.begin().await?;
    let mut graduated = 0usize;
    let mut skipped = 0usize;
    let mut held = 0usize;

    for student in students {
        ensure_student_exists_in_tx(&mut tx, student.student_id).await?;
        let graduation = graduate_student_in_tx(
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
        if graduation.is_some() {
            graduated += 1;
        } else {
            skipped += 1;
        }
    }

    for hold in holds {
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
    let (date_changed, date_val) = patch_copy_parts(&input.graduation_date);
    let (cert_changed, cert_val) = patch_str_parts(&input.certificate_no);
    let (note_changed, note_val) = patch_str_parts(&input.note);

    let row = sqlx::query_as::<_, GraduationRow>(
        "WITH updated AS ( \
           UPDATE student_graduations \
           SET academic_year_id = COALESCE($2, academic_year_id), \
               graduation_date = CASE WHEN $3 THEN $4 ELSE graduation_date END, \
               certificate_no = CASE WHEN $5 THEN $6 ELSE certificate_no END, \
               note = CASE WHEN $7 THEN $8 ELSE note END, \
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
    .bind(input.academic_year_id)
    .bind(date_changed)
    .bind(date_val.map(jiff_sqlx::Date::from))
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
    let mut tx = pool.begin().await?;
    let student_id: Option<Uuid> = sqlx::query_scalar(
        "UPDATE student_graduations \
         SET deleted_at = now(), updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING student_id",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(student_id) = student_id else {
        return Ok(false);
    };
    reactivate_student_in_tx(&mut tx, student_id).await?;
    tx.commit().await?;
    Ok(true)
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
