use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::{DETAIL_SELECT, TeachingAssignmentDetailRow};
use crate::modules::teaching_assignments::domain::TeachingLoadDto;

#[derive(FromRow)]
struct TeachingLoadRow {
    classroom_count: i64,
    subject_count: i64,
}

pub(crate) async fn find_details_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<TeachingAssignmentDetailRow>, AppError> {
    let sql = format!(
        "{DETAIL_SELECT}
         WHERE ta.id = ANY($1) AND ta.deleted_at IS NULL
         ORDER BY g.level ASC, length(c.code) ASC, c.code ASC, ta.id ASC"
    );
    let rows: Vec<TeachingAssignmentDetailRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(ids)
        .fetch_all(pool)
        .await?;
    Ok(rows)
}

pub(crate) async fn find_details_by_employee(
    pool: &PgPool,
    employee_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<TeachingAssignmentDetailRow>, AppError> {
    let sql = format!(
        "{DETAIL_SELECT}
         WHERE ta.employee_id = $1
           AND ta.semester_id = $2
           AND ta.deleted_at IS NULL
         ORDER BY g.level ASC, length(c.code) ASC, c.code ASC, ta.id ASC"
    );
    let rows: Vec<TeachingAssignmentDetailRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(employee_id)
        .bind(semester_id)
        .fetch_all(pool)
        .await?;
    Ok(rows)
}

pub(crate) async fn find_details_by_classroom(
    pool: &PgPool,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<TeachingAssignmentDetailRow>, AppError> {
    let sql = format!(
        "{DETAIL_SELECT}
         WHERE ta.classroom_id = $1
           AND ta.semester_id = $2
           AND ta.deleted_at IS NULL
         ORDER BY subj.name ASC, ta.id ASC"
    );
    let rows: Vec<TeachingAssignmentDetailRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(classroom_id)
        .bind(semester_id)
        .fetch_all(pool)
        .await?;
    Ok(rows)
}

pub(crate) async fn find_id_by_tuple(
    pool: &PgPool,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    let id: Option<Uuid> = sqlx::query_scalar(
        "SELECT ta.id
         FROM teaching_assignments ta
         JOIN classrooms c ON c.id = ta.classroom_id
         JOIN subjects subj ON subj.id = ta.subject_id
         JOIN semesters s ON s.id = ta.semester_id
         WHERE ta.classroom_id = $1
           AND ta.subject_id = $2
           AND ta.semester_id = $3
           AND ta.deleted_at IS NULL
           AND c.deleted_at IS NULL
           AND subj.deleted_at IS NULL
           AND s.deleted_at IS NULL
         ORDER BY ta.id ASC
         LIMIT 1",
    )
    .bind(classroom_id)
    .bind(subject_id)
    .bind(semester_id)
    .fetch_optional(pool)
    .await?;
    Ok(id)
}

pub(crate) async fn list_teacher_ids(
    pool: &PgPool,
    semester_id: Option<Uuid>,
) -> Result<Vec<Uuid>, AppError> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT employee_id
         FROM teaching_assignments
         WHERE deleted_at IS NULL
           AND ($1::uuid IS NULL OR semester_id = $1)
         ORDER BY employee_id ASC",
    )
    .bind(semester_id)
    .fetch_all(pool)
    .await?;
    Ok(ids)
}

pub(crate) async fn list_employee_ids_for_academic_year(
    pool: &PgPool,
    academic_year_id: Uuid,
) -> Result<Vec<Uuid>, AppError> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT employee_id FROM (
             SELECT ta.employee_id
             FROM teaching_assignments ta
             JOIN semesters s ON s.id = ta.semester_id
             WHERE ta.deleted_at IS NULL
               AND s.deleted_at IS NULL
               AND s.academic_year_id = $1
             UNION
             SELECT cs.employee_id
             FROM classroom_supervisors cs
             JOIN semesters s ON s.id = cs.semester_id
             WHERE cs.deleted_at IS NULL
               AND s.deleted_at IS NULL
               AND s.academic_year_id = $1
         ) employees
         ORDER BY employee_id ASC",
    )
    .bind(academic_year_id)
    .fetch_all(pool)
    .await?;
    Ok(ids)
}

pub(crate) async fn summarize_load(
    pool: &PgPool,
    employee_id: Uuid,
    semester_id: Uuid,
) -> Result<TeachingLoadDto, AppError> {
    let row: TeachingLoadRow = sqlx::query_as(
        "SELECT
             COUNT(DISTINCT ta.classroom_id)::bigint AS classroom_count,
             COUNT(DISTINCT ta.subject_id)::bigint AS subject_count
         FROM teaching_assignments ta
         JOIN classrooms c ON c.id = ta.classroom_id
         JOIN subjects subj ON subj.id = ta.subject_id
         JOIN semesters s ON s.id = ta.semester_id
         WHERE ta.employee_id = $1
           AND ta.semester_id = $2
           AND ta.deleted_at IS NULL
           AND c.deleted_at IS NULL
           AND subj.deleted_at IS NULL
           AND s.deleted_at IS NULL",
    )
    .bind(employee_id)
    .bind(semester_id)
    .fetch_one(pool)
    .await?;
    Ok(TeachingLoadDto {
        classroom_count: row.classroom_count,
        subject_count: row.subject_count,
    })
}

pub(crate) async fn exists(
    pool: &PgPool,
    id: Uuid,
    employee_id: Option<Uuid>,
) -> Result<bool, AppError> {
    let found: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1
            FROM teaching_assignments
            WHERE id = $1
              AND deleted_at IS NULL
              AND ($2::uuid IS NULL OR employee_id = $2)
        )",
    )
    .bind(id)
    .bind(employee_id)
    .fetch_one(pool)
    .await?;
    Ok(found)
}
