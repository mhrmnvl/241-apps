use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

fn map_enrollment_db_err(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err {
        match (db_err.code().as_deref(), db_err.constraint()) {
            (Some("23505"), Some("student_enrollments_student_semester_active_key")) => {
                return AppError::conflict(
                    "DUPLICATE_ENROLLMENT",
                    "Student is already enrolled in this semester",
                );
            }
            (Some("23503"), Some("student_enrollments_student_id_fkey")) => {
                return AppError::not_found("Student not found");
            }
            _ => {}
        }
    }
    AppError::from(err)
}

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
    .await
    .map_err(map_enrollment_db_err)?;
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
    .await
    .map_err(map_enrollment_db_err)?;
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
    .await
    .map_err(map_enrollment_db_err)?;
    Ok(restored)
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
