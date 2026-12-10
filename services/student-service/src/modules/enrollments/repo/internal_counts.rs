use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::enrollments::domain::{ClassroomCountDto, RolloverResultDto, SemesterCountDto};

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

pub(crate) async fn rollover_to_semester(
    pool: &PgPool,
    source_semester_id: Uuid,
    target_semester_id: Uuid,
    classroom_id_map: &HashMap<Uuid, Uuid>,
) -> Result<RolloverResultDto, AppError> {
    let mut tx = pool.begin().await?;
    let source = sqlx::query_as::<_, (Uuid, Uuid)>(
        "SELECT student_id, classroom_id FROM student_enrollments \
         WHERE semester_id = $1 AND status = 'ACTIVE' AND deleted_at IS NULL \
         ORDER BY id ASC",
    )
    .bind(source_semester_id)
    .fetch_all(&mut *tx)
    .await?;

    let mut created = 0usize;
    let mut skipped = 0usize;
    for (student_id, source_classroom_id) in source {
        let Some(&target_classroom_id) = classroom_id_map.get(&source_classroom_id) else {
            continue;
        };
        let inserted: Option<Uuid> = sqlx::query_scalar(
            "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) \
             VALUES ($1, $2, $3, 'ACTIVE') \
             ON CONFLICT (student_id, semester_id) WHERE deleted_at IS NULL DO NOTHING \
             RETURNING id",
        )
        .bind(student_id)
        .bind(target_classroom_id)
        .bind(target_semester_id)
        .fetch_optional(&mut *tx)
        .await?;
        if inserted.is_some() {
            created += 1;
        } else {
            skipped += 1;
        }
    }
    tx.commit().await?;
    Ok(RolloverResultDto { created, skipped })
}
