use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::EnrollmentRow;

pub(crate) async fn search_rows(
    pool: &PgPool,
    student_id: Option<Uuid>,
    classroom_id: Option<Uuid>,
    semester_id: Option<Uuid>,
    limit: i64,
) -> Result<Vec<EnrollmentRow>, AppError> {
    let rows = sqlx::query_as::<_, EnrollmentRow>(
        "SELECT e.id, e.student_id, e.classroom_id, e.semester_id, e.status, \
                e.enrolled_at, e.ended_at, e.note, \
                s.user_id AS student_user_id, s.nis AS student_nis, s.nisn AS student_nisn \
         FROM student_enrollments e \
         JOIN students s ON s.id = e.student_id \
         WHERE e.deleted_at IS NULL \
           AND ($1::uuid IS NULL OR e.student_id = $1) \
           AND ($2::uuid IS NULL OR e.classroom_id = $2) \
           AND ($3::uuid IS NULL OR e.semester_id = $3) \
         ORDER BY e.enrolled_at DESC, e.id ASC \
         LIMIT $4",
    )
    .bind(student_id)
    .bind(classroom_id)
    .bind(semester_id)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub(crate) async fn list_active_by_classroom(
    pool: &PgPool,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
    limit: i64,
) -> Result<Vec<EnrollmentRow>, AppError> {
    let rows = sqlx::query_as::<_, EnrollmentRow>(
        "SELECT e.id, e.student_id, e.classroom_id, e.semester_id, e.status, \
                e.enrolled_at, e.ended_at, e.note, \
                s.user_id AS student_user_id, s.nis AS student_nis, s.nisn AS student_nisn \
         FROM student_enrollments e \
         JOIN students s ON s.id = e.student_id \
         WHERE e.classroom_id = $1 \
           AND e.status = 'ACTIVE' \
           AND e.deleted_at IS NULL \
           AND ($2::uuid IS NULL OR e.semester_id = $2) \
         ORDER BY e.enrolled_at DESC, e.id ASC \
         LIMIT $3",
    )
    .bind(classroom_id)
    .bind(semester_id)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub(crate) async fn find_active_row(
    pool: &PgPool,
    student_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<Option<EnrollmentRow>, AppError> {
    let row = sqlx::query_as::<_, EnrollmentRow>(
        "SELECT e.id, e.student_id, e.classroom_id, e.semester_id, e.status, \
                e.enrolled_at, e.ended_at, e.note, \
                s.user_id AS student_user_id, s.nis AS student_nis, s.nisn AS student_nisn \
         FROM student_enrollments e \
         JOIN students s ON s.id = e.student_id \
         WHERE e.student_id = $1 \
           AND e.status = 'ACTIVE' \
           AND e.deleted_at IS NULL \
           AND ($2::uuid IS NULL OR e.semester_id = $2) \
         ORDER BY e.enrolled_at DESC, e.id ASC \
         LIMIT 1",
    )
    .bind(student_id)
    .bind(semester_id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub(crate) async fn find_many_active_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<EnrollmentRow>, AppError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, EnrollmentRow>(
        "SELECT e.id, e.student_id, e.classroom_id, e.semester_id, e.status, \
                e.enrolled_at, e.ended_at, e.note, \
                s.user_id AS student_user_id, s.nis AS student_nis, s.nisn AS student_nisn \
         FROM student_enrollments e \
         JOIN students s ON s.id = e.student_id \
         WHERE e.id = ANY($1) \
           AND e.status = 'ACTIVE' \
           AND e.deleted_at IS NULL \
         ORDER BY e.id ASC",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}
