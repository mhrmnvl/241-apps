use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::RawEnrollmentRow;

pub(crate) async fn find_by_id_for_update(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<RawEnrollmentRow>, AppError> {
    let row = sqlx::query_as::<_, RawEnrollmentRow>(
        "SELECT id, student_id, classroom_id, semester_id, status \
         FROM student_enrollments \
         WHERE id = $1 AND deleted_at IS NULL \
         FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(row)
}

pub(crate) async fn find_many_by_ids_for_update(
    tx: &mut Transaction<'_, Postgres>,
    ids: &[Uuid],
) -> Result<Vec<RawEnrollmentRow>, AppError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, RawEnrollmentRow>(
        "SELECT id, student_id, classroom_id, semester_id, status \
         FROM student_enrollments \
         WHERE id = ANY($1) AND deleted_at IS NULL \
         ORDER BY id ASC \
         FOR UPDATE",
    )
    .bind(ids)
    .fetch_all(&mut **tx)
    .await?;
    Ok(rows)
}

pub(crate) async fn find_live_duplicate_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    student_id: Uuid,
    semester_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    let id = sqlx::query_scalar(
        "SELECT id FROM student_enrollments \
         WHERE student_id = $1 AND semester_id = $2 AND deleted_at IS NULL \
         LIMIT 1",
    )
    .bind(student_id)
    .bind(semester_id)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(id)
}

pub(crate) async fn find_soft_deleted_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    student_id: Uuid,
    semester_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    let id = sqlx::query_scalar(
        "SELECT id FROM student_enrollments \
         WHERE student_id = $1 AND semester_id = $2 AND deleted_at IS NOT NULL \
         ORDER BY deleted_at DESC, id ASC \
         LIMIT 1",
    )
    .bind(student_id)
    .bind(semester_id)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(id)
}

pub(crate) async fn count_active_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<i64, AppError> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM student_enrollments \
         WHERE classroom_id = $1 AND semester_id = $2 \
           AND status = 'ACTIVE' AND deleted_at IS NULL",
    )
    .bind(classroom_id)
    .bind(semester_id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(count)
}
