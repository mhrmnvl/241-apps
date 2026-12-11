use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use super::{CandidateEnrollmentRow, GraduationRow, HoldRow, LatestHoldRow};

const SELECT_GRADUATION: &str = "\
    SELECT g.id, g.student_id, g.academic_year_id, g.graduation_date, \
           g.certificate_no, g.note, g.created_at, g.updated_at, \
           s.user_id AS student_user_id, s.nis AS student_nis, s.nisn AS student_nisn \
    FROM student_graduations g \
    JOIN students s ON s.id = g.student_id";

pub(crate) async fn list_paginated(
    pool: &PgPool,
    academic_year_id: Option<Uuid>,
    page: NormalizedPagination,
) -> Result<(Vec<GraduationRow>, i64), AppError> {
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) \
         FROM student_graduations g \
         WHERE g.deleted_at IS NULL \
           AND ($1::uuid IS NULL OR g.academic_year_id = $1)",
    )
    .bind(academic_year_id)
    .fetch_one(pool)
    .await?;

    let sql = format!(
        "{SELECT_GRADUATION} \
         WHERE g.deleted_at IS NULL \
           AND ($1::uuid IS NULL OR g.academic_year_id = $1) \
         ORDER BY g.created_at DESC, g.id ASC \
         LIMIT $2 OFFSET $3"
    );
    let rows = sqlx::query_as::<_, GraduationRow>(sqlx::AssertSqlSafe(sql))
        .bind(academic_year_id)
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;

    Ok((rows, total))
}

pub(crate) async fn list_all_matching(
    pool: &PgPool,
    academic_year_id: Option<Uuid>,
) -> Result<Vec<GraduationRow>, AppError> {
    let sql = format!(
        "{SELECT_GRADUATION} \
         WHERE g.deleted_at IS NULL \
           AND ($1::uuid IS NULL OR g.academic_year_id = $1) \
         ORDER BY g.created_at DESC, g.id ASC"
    );
    let rows = sqlx::query_as::<_, GraduationRow>(sqlx::AssertSqlSafe(sql))
        .bind(academic_year_id)
        .fetch_all(pool)
        .await?;
    Ok(rows)
}

pub(crate) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<GraduationRow>, AppError> {
    let sql = format!("{SELECT_GRADUATION} WHERE g.id = $1 AND g.deleted_at IS NULL");
    let row = sqlx::query_as::<_, GraduationRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

pub(crate) async fn find_candidate_enrollments(
    pool: &PgPool,
    semester_ids: &[Uuid],
    classroom_ids: &[Uuid],
) -> Result<Vec<CandidateEnrollmentRow>, AppError> {
    if semester_ids.is_empty() || classroom_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, CandidateEnrollmentRow>(
        "SELECT student_id, classroom_id, student_nis, student_user_id \
         FROM ( \
           SELECT DISTINCT ON (e.student_id) \
                  e.student_id, e.classroom_id, \
                  s.nis AS student_nis, s.user_id AS student_user_id \
           FROM student_enrollments e \
           JOIN students s ON s.id = e.student_id \
           WHERE e.semester_id = ANY($1) \
             AND e.classroom_id = ANY($2) \
             AND e.status = 'ACTIVE' \
             AND e.deleted_at IS NULL \
             AND s.status = 'ACTIVE' \
             AND s.deleted_at IS NULL \
             AND NOT EXISTS ( \
               SELECT 1 FROM student_graduations g \
               WHERE g.student_id = s.id AND g.deleted_at IS NULL \
             ) \
           ORDER BY e.student_id, e.enrolled_at DESC, e.id ASC \
         ) candidates \
         ORDER BY student_nis ASC, student_id ASC",
    )
    .bind(semester_ids)
    .bind(classroom_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub(crate) async fn find_latest_holds_for_students(
    pool: &PgPool,
    student_ids: &[Uuid],
) -> Result<Vec<LatestHoldRow>, AppError> {
    if student_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, LatestHoldRow>(
        "SELECT DISTINCT ON (student_id) \
                student_id, academic_year_id, reason, decided_at \
         FROM student_graduation_holds \
         WHERE student_id = ANY($1) \
         ORDER BY student_id, decided_at DESC, id ASC",
    )
    .bind(student_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub(crate) async fn list_holds(
    pool: &PgPool,
    academic_year_id: Option<Uuid>,
) -> Result<Vec<HoldRow>, AppError> {
    let rows = sqlx::query_as::<_, HoldRow>(
        "SELECT h.id, h.student_id, h.academic_year_id, h.reason, h.decided_at, \
                s.nis AS student_nis, s.user_id AS student_user_id \
         FROM student_graduation_holds h \
         JOIN students s ON s.id = h.student_id \
         WHERE ($1::uuid IS NULL OR h.academic_year_id = $1) \
         ORDER BY h.decided_at DESC, s.nis ASC, h.id ASC",
    )
    .bind(academic_year_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}
