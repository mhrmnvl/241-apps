use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use super::{EnrollmentRow, RawEnrollmentRow};
use crate::modules::enrollments::domain::EnrollmentStatus;

pub(crate) struct ListQuerySpec<'a> {
    pub student_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub status: Option<EnrollmentStatus>,
    pub semester_ids: Option<&'a [Uuid]>,
}

pub(crate) async fn list(
    pool: &PgPool,
    spec: &ListQuerySpec<'_>,
    page: NormalizedPagination,
) -> Result<(Vec<EnrollmentRow>, i64), AppError> {
    let status = spec.status.map(EnrollmentStatus::as_str);
    let rows = sqlx::query_as::<_, EnrollmentRow>(
        "SELECT e.id, e.student_id, e.classroom_id, e.semester_id, e.status, \
                e.enrolled_at, e.ended_at, e.note, \
                s.user_id AS student_user_id, s.nis AS student_nis, s.nisn AS student_nisn \
         FROM student_enrollments e \
         JOIN students s ON s.id = e.student_id \
         WHERE e.deleted_at IS NULL \
           AND ($1::uuid IS NULL OR e.student_id = $1) \
           AND ($2::uuid IS NULL OR e.classroom_id = $2) \
           AND ($3::text IS NULL OR e.status = $3) \
           AND ($4::uuid[] IS NULL OR e.semester_id = ANY($4)) \
         ORDER BY e.enrolled_at DESC, e.id ASC \
         LIMIT $5 OFFSET $6",
    )
    .bind(spec.student_id)
    .bind(spec.classroom_id)
    .bind(status)
    .bind(spec.semester_ids)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(pool)
    .await?;

    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) \
         FROM student_enrollments e \
         WHERE e.deleted_at IS NULL \
           AND ($1::uuid IS NULL OR e.student_id = $1) \
           AND ($2::uuid IS NULL OR e.classroom_id = $2) \
           AND ($3::text IS NULL OR e.status = $3) \
           AND ($4::uuid[] IS NULL OR e.semester_id = ANY($4))",
    )
    .bind(spec.student_id)
    .bind(spec.classroom_id)
    .bind(status)
    .bind(spec.semester_ids)
    .fetch_one(pool)
    .await?;

    Ok((rows, total))
}

pub(crate) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<EnrollmentRow>, AppError> {
    let row = sqlx::query_as::<_, EnrollmentRow>(
        "SELECT e.id, e.student_id, e.classroom_id, e.semester_id, e.status, \
                e.enrolled_at, e.ended_at, e.note, \
                s.user_id AS student_user_id, s.nis AS student_nis, s.nisn AS student_nisn \
         FROM student_enrollments e \
         JOIN students s ON s.id = e.student_id \
         WHERE e.id = $1 AND e.deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub(crate) async fn find_raw_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<RawEnrollmentRow>, AppError> {
    let row = sqlx::query_as::<_, RawEnrollmentRow>(
        "SELECT id, student_id, classroom_id, semester_id, status \
         FROM student_enrollments \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub(crate) async fn find_raw_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<RawEnrollmentRow>, AppError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, RawEnrollmentRow>(
        "SELECT id, student_id, classroom_id, semester_id, status \
         FROM student_enrollments \
         WHERE id = ANY($1) AND deleted_at IS NULL \
         ORDER BY id ASC",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub(crate) async fn find_live_duplicate(
    pool: &PgPool,
    student_id: Uuid,
    semester_id: Uuid,
) -> Result<Option<RawEnrollmentRow>, AppError> {
    let row = sqlx::query_as::<_, RawEnrollmentRow>(
        "SELECT id, student_id, classroom_id, semester_id, status \
         FROM student_enrollments \
         WHERE student_id = $1 AND semester_id = $2 AND deleted_at IS NULL \
         LIMIT 1",
    )
    .bind(student_id)
    .bind(semester_id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub(crate) async fn find_active_semester_for_student(
    pool: &PgPool,
    student_id: Uuid,
) -> Result<Option<(Uuid, Uuid)>, AppError> {
    let row = sqlx::query_as::<_, (Uuid, Uuid)>(
        "SELECT classroom_id, semester_id FROM student_enrollments \
         WHERE student_id = $1 AND status = 'ACTIVE' AND deleted_at IS NULL \
         ORDER BY enrolled_at DESC, id ASC \
         LIMIT 1",
    )
    .bind(student_id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub(crate) async fn list_active_for_semester(
    pool: &PgPool,
    semester_id: Uuid,
) -> Result<Vec<(Uuid, Uuid)>, AppError> {
    let rows = sqlx::query_as::<_, (Uuid, Uuid)>(
        "SELECT student_id, classroom_id FROM student_enrollments \
         WHERE semester_id = $1 AND status = 'ACTIVE' AND deleted_at IS NULL \
         ORDER BY id ASC",
    )
    .bind(semester_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}
