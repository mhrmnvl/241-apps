use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::enrollments::domain::{ClassroomCountDto, SemesterCountDto};

pub(crate) async fn count_active_by_classrooms(
    pool: &PgPool,
    classroom_ids: &[Uuid],
    semester_id: Uuid,
) -> Result<Vec<ClassroomCountDto>, AppError> {
    if classroom_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, (Uuid, i64)>(
        "SELECT classroom_id, COUNT(*)::bigint \
         FROM student_enrollments \
         WHERE classroom_id = ANY($1) \
           AND semester_id = $2 \
           AND status = 'ACTIVE' \
           AND deleted_at IS NULL \
         GROUP BY classroom_id \
         ORDER BY classroom_id ASC",
    )
    .bind(classroom_ids)
    .bind(semester_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(classroom_id, count)| ClassroomCountDto {
            classroom_id,
            count,
        })
        .collect())
}

pub(crate) async fn count_by_semesters(
    pool: &PgPool,
    semester_ids: &[Uuid],
) -> Result<Vec<SemesterCountDto>, AppError> {
    if semester_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, (Uuid, i64)>(
        "SELECT semester_id, COUNT(*)::bigint \
         FROM student_enrollments \
         WHERE semester_id = ANY($1) AND deleted_at IS NULL \
         GROUP BY semester_id \
         ORDER BY semester_id ASC",
    )
    .bind(semester_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(semester_id, count)| SemesterCountDto { semester_id, count })
        .collect())
}

pub(crate) async fn count_active_by_ids(pool: &PgPool, ids: &[Uuid]) -> Result<i64, AppError> {
    if ids.is_empty() {
        return Ok(0);
    }
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM student_enrollments \
         WHERE id = ANY($1) AND status = 'ACTIVE' AND deleted_at IS NULL",
    )
    .bind(ids)
    .fetch_one(pool)
    .await?;
    Ok(count)
}

pub(crate) async fn count_by_classroom(pool: &PgPool, classroom_id: Uuid) -> Result<i64, AppError> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM student_enrollments \
         WHERE classroom_id = $1 AND deleted_at IS NULL",
    )
    .bind(classroom_id)
    .fetch_one(pool)
    .await?;
    Ok(count)
}

pub(crate) async fn count_by_semester(pool: &PgPool, semester_id: Uuid) -> Result<i64, AppError> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM student_enrollments \
         WHERE semester_id = $1 AND deleted_at IS NULL",
    )
    .bind(semester_id)
    .fetch_one(pool)
    .await?;
    Ok(count)
}
