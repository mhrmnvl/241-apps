use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

pub(crate) fn duplicate_enrollment() -> AppError {
    AppError::conflict("DUPLICATE_ENROLLMENT")
}

pub(super) fn map_enrollment_db_err(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err {
        match (db_err.code().as_deref(), db_err.constraint()) {
            (Some("23505"), Some("student_enrollments_student_semester_active_key")) => {
                return duplicate_enrollment();
            }
            (Some("23503"), Some("student_enrollments_student_id_fkey")) => {
                return AppError::not_found("STUDENT_NOT_FOUND");
            }
            _ => {}
        }
    }
    AppError::from(err)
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

pub(crate) async fn soft_delete(pool: &PgPool, ids: &[Uuid]) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let deleted = sqlx::query(
        "UPDATE student_enrollments \
         SET deleted_at = now() \
         WHERE id = ANY($1) AND deleted_at IS NULL",
    )
    .bind(ids)
    .execute(&mut *tx)
    .await?;
    if usize::try_from(deleted.rows_affected()) != Ok(ids.len()) {
        return Err(AppError::not_found("ENROLLMENT_NOT_FOUND"));
    }
    tx.commit().await?;
    Ok(())
}
