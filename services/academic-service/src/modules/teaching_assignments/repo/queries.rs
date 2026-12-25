use std::collections::HashMap;

use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::{TEACHING_ASSIGNMENT_SELECT, TeachingAssignmentRow};
use crate::modules::teaching_assignments::domain::TeachingAssignmentListFilter;

#[derive(FromRow)]
struct ClassroomAcademicYearRow {
    id: Uuid,
    academic_year_id: Uuid,
}

const LIVE_PREDICATE: &str = "
    ta.deleted_at IS NULL
    AND c.deleted_at IS NULL
    AND g.deleted_at IS NULL
    AND s.deleted_at IS NULL
    AND ay.deleted_at IS NULL
    AND subj.deleted_at IS NULL
";

pub(crate) async fn list_paged(
    pool: &PgPool,
    filter: &TeachingAssignmentListFilter,
    resolved_semester_id: Option<Uuid>,
    teacher_ids: Option<&[Uuid]>,
    page: NormalizedPagination,
) -> Result<(Vec<TeachingAssignmentRow>, i64), AppError> {
    let count_sql = format!(
        "SELECT COUNT(*)
         FROM teaching_assignments ta
         JOIN subjects subj ON subj.id = ta.subject_id
         JOIN classrooms c ON c.id = ta.classroom_id
         JOIN grades g ON g.id = c.grade_id
         JOIN semesters s ON s.id = ta.semester_id
         JOIN academic_years ay ON ay.id = s.academic_year_id
         WHERE {LIVE_PREDICATE}
           AND ($1::uuid IS NULL OR ta.employee_id = $1)
           AND ($2::uuid IS NULL OR ta.classroom_id = $2)
           AND ($3::uuid IS NULL OR ta.subject_id = $3)
           AND ($4::uuid IS NULL OR ta.semester_id = $4)
           AND ($5::uuid[] IS NULL OR ta.employee_id = ANY($5))"
    );
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql))
        .bind(filter.employee_id)
        .bind(filter.classroom_id)
        .bind(filter.subject_id)
        .bind(resolved_semester_id)
        .bind(teacher_ids)
        .fetch_one(pool)
        .await?;

    let rows_sql = format!(
        "{TEACHING_ASSIGNMENT_SELECT}
         WHERE {LIVE_PREDICATE}
           AND ($1::uuid IS NULL OR ta.employee_id = $1)
           AND ($2::uuid IS NULL OR ta.classroom_id = $2)
           AND ($3::uuid IS NULL OR ta.subject_id = $3)
           AND ($4::uuid IS NULL OR ta.semester_id = $4)
           AND ($5::uuid[] IS NULL OR ta.employee_id = ANY($5))
         ORDER BY g.level ASC, length(c.code) ASC, c.code ASC, ta.id ASC
         LIMIT $6 OFFSET $7"
    );
    let rows: Vec<TeachingAssignmentRow> = sqlx::query_as(sqlx::AssertSqlSafe(rows_sql))
        .bind(filter.employee_id)
        .bind(filter.classroom_id)
        .bind(filter.subject_id)
        .bind(resolved_semester_id)
        .bind(teacher_ids)
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;

    Ok((rows, total))
}

pub(crate) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<TeachingAssignmentRow>, AppError> {
    let sql = format!("{TEACHING_ASSIGNMENT_SELECT} WHERE ta.id = $1 AND {LIVE_PREDICATE}");
    let row: Option<TeachingAssignmentRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

pub(crate) async fn find_by_ids_ordered(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<TeachingAssignmentRow>, AppError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!(
        "{TEACHING_ASSIGNMENT_SELECT}
         JOIN UNNEST($1::uuid[]) WITH ORDINALITY AS ord_ids(id, ord) ON ord_ids.id = ta.id
         WHERE {LIVE_PREDICATE}
         ORDER BY ord_ids.ord ASC"
    );
    let rows: Vec<TeachingAssignmentRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(ids)
        .fetch_all(pool)
        .await?;
    Ok(rows)
}

pub(crate) async fn find_live_semester_academic_year(
    pool: &PgPool,
    semester_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    let academic_year_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT s.academic_year_id
         FROM semesters s
         JOIN academic_years ay ON ay.id = s.academic_year_id
         WHERE s.id = $1 AND s.deleted_at IS NULL AND ay.deleted_at IS NULL",
    )
    .bind(semester_id)
    .fetch_optional(pool)
    .await?;
    Ok(academic_year_id)
}

pub(crate) async fn live_subject_exists(pool: &PgPool, subject_id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM subjects WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(subject_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(crate) async fn find_live_classroom_academic_year(
    pool: &PgPool,
    classroom_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    let academic_year_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT c.academic_year_id
         FROM classrooms c
         JOIN grades g ON g.id = c.grade_id
         JOIN academic_years ay ON ay.id = c.academic_year_id
         WHERE c.id = $1
           AND c.deleted_at IS NULL
           AND g.deleted_at IS NULL
           AND ay.deleted_at IS NULL",
    )
    .bind(classroom_id)
    .fetch_optional(pool)
    .await?;
    Ok(academic_year_id)
}

pub(crate) async fn find_live_classrooms_academic_years(
    pool: &PgPool,
    classroom_ids: &[Uuid],
) -> Result<HashMap<Uuid, Uuid>, AppError> {
    let rows: Vec<ClassroomAcademicYearRow> = sqlx::query_as(
        "SELECT c.id, c.academic_year_id
         FROM classrooms c
         JOIN grades g ON g.id = c.grade_id
         JOIN academic_years ay ON ay.id = c.academic_year_id
         WHERE c.id = ANY($1)
           AND c.deleted_at IS NULL
           AND g.deleted_at IS NULL
           AND ay.deleted_at IS NULL",
    )
    .bind(classroom_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| (row.id, row.academic_year_id))
        .collect())
}

pub(crate) async fn has_duplicate(
    pool: &PgPool,
    employee_id: Uuid,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Uuid,
    exclude_id: Option<Uuid>,
) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1
            FROM teaching_assignments
            WHERE employee_id = $1
              AND classroom_id = $2
              AND subject_id = $3
              AND semester_id = $4
              AND deleted_at IS NULL
              AND ($5::uuid IS NULL OR id <> $5)
        )",
    )
    .bind(employee_id)
    .bind(classroom_id)
    .bind(subject_id)
    .bind(semester_id)
    .bind(exclude_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}
