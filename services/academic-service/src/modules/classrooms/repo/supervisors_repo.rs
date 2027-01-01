use service_kit::error::AppError;
use service_kit::pagination::NormalizedPagination;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::context_queries::ContextSupervisorRow;
use crate::modules::classrooms::domain::roles::{
    ClassroomSupervisorListFilter, CreateClassroomSupervisorInput, UpdateClassroomSupervisorInput,
};

const SUPERVISOR_SELECT: &str = "
    SELECT
        cs.id, cs.classroom_id, cs.employee_id, cs.semester_id,
        c.grade_id AS c_grade_id, c.academic_year_id AS c_academic_year_id,
        c.code AS c_code, c.name AS c_name, c.capacity AS c_capacity, c.is_active AS c_is_active,
        s.academic_year_id AS s_academic_year_id, s.type_id AS s_type_id,
        s.start_date AS s_start_date, s.end_date AS s_end_date, s.is_active AS s_is_active,
        ay.id AS ay_id, ay.name AS ay_name, ay.is_active AS ay_is_active
    FROM classroom_supervisors cs
    JOIN classrooms c ON c.id = cs.classroom_id
    JOIN semesters s ON s.id = cs.semester_id
    JOIN academic_years ay ON ay.id = s.academic_year_id
";

pub(crate) async fn list_paged(
    pool: &PgPool,
    filter: &ClassroomSupervisorListFilter,
    resolved_semester_id: Option<Uuid>,
    page: NormalizedPagination,
) -> Result<(Vec<ContextSupervisorRow>, i64), AppError> {
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM classroom_supervisors cs
         JOIN classrooms c ON c.id = cs.classroom_id
         JOIN semesters s ON s.id = cs.semester_id
         JOIN academic_years ay ON ay.id = s.academic_year_id
         WHERE cs.deleted_at IS NULL
           AND c.deleted_at IS NULL
           AND s.deleted_at IS NULL
           AND ay.deleted_at IS NULL
           AND ($1::uuid IS NULL OR cs.classroom_id = $1)
           AND ($2::uuid IS NULL OR cs.employee_id = $2)
           AND ($3::uuid IS NULL OR cs.semester_id = $3)",
    )
    .bind(filter.classroom_id)
    .bind(filter.employee_id)
    .bind(resolved_semester_id)
    .fetch_one(pool)
    .await?;

    let sql = format!(
        "{SUPERVISOR_SELECT}
         WHERE cs.deleted_at IS NULL
           AND c.deleted_at IS NULL
           AND s.deleted_at IS NULL
           AND ay.deleted_at IS NULL
           AND ($1::uuid IS NULL OR cs.classroom_id = $1)
           AND ($2::uuid IS NULL OR cs.employee_id = $2)
           AND ($3::uuid IS NULL OR cs.semester_id = $3)
         ORDER BY ay.name DESC, cs.id ASC
         LIMIT $4 OFFSET $5"
    );
    let rows: Vec<ContextSupervisorRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(filter.classroom_id)
        .bind(filter.employee_id)
        .bind(resolved_semester_id)
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;

    Ok((rows, total))
}

pub(crate) async fn find_by_id<'a>(
    pool: impl sqlx::Executor<'a, Database = sqlx::Postgres>,
    id: Uuid,
    lock: bool,
) -> Result<Option<ContextSupervisorRow>, AppError> {
    let lock_clause = if lock { " FOR UPDATE OF cs" } else { "" };
    let sql = format!(
        "{SUPERVISOR_SELECT}
         WHERE cs.id = $1
           AND cs.deleted_at IS NULL
           AND c.deleted_at IS NULL
           AND s.deleted_at IS NULL
           AND ay.deleted_at IS NULL{lock_clause}"
    );
    let row: Option<ContextSupervisorRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

pub(crate) async fn has_duplicate(
    pool: &mut PgConnection,
    classroom_id: Uuid,
    semester_id: Uuid,
    exclude_id: Option<Uuid>,
) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1
            FROM classroom_supervisors
            WHERE classroom_id = $1
              AND semester_id = $2
              AND deleted_at IS NULL
              AND ($3::uuid IS NULL OR id <> $3)
        )",
    )
    .bind(classroom_id)
    .bind(semester_id)
    .bind(exclude_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(crate) async fn insert(
    pool: &mut PgConnection,
    input: &CreateClassroomSupervisorInput,
) -> Result<ContextSupervisorRow, AppError> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO classroom_supervisors (classroom_id, employee_id, semester_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(input.classroom_id)
    .bind(input.employee_id)
    .bind(input.semester_id)
    .fetch_one(&mut *pool)
    .await?;
    find_by_id(pool, id, false)
        .await?
        .ok_or_else(|| AppError::not_found("HOMEROOM_TEACHER_NOT_FOUND"))
}

pub(crate) async fn update(
    pool: &mut PgConnection,
    id: Uuid,
    input: &UpdateClassroomSupervisorInput,
) -> Result<ContextSupervisorRow, AppError> {
    let updated: Option<Uuid> = sqlx::query_scalar(
        "UPDATE classroom_supervisors
         SET classroom_id = COALESCE($2, classroom_id),
             employee_id = COALESCE($3, employee_id),
             semester_id = COALESCE($4, semester_id)
         WHERE id = $1 AND deleted_at IS NULL RETURNING id",
    )
    .bind(id)
    .bind(input.classroom_id)
    .bind(input.employee_id)
    .bind(input.semester_id)
    .fetch_optional(&mut *pool)
    .await?;
    let updated_id = updated.ok_or_else(|| AppError::not_found("HOMEROOM_TEACHER_NOT_FOUND"))?;
    find_by_id(pool, updated_id, false)
        .await?
        .ok_or_else(|| AppError::not_found("HOMEROOM_TEACHER_NOT_FOUND"))
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let deleted: Option<Uuid> = sqlx::query_scalar(
        "UPDATE classroom_supervisors SET deleted_at = now()
         WHERE id = $1 AND deleted_at IS NULL RETURNING id",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    if deleted.is_none() {
        return Err(AppError::not_found("HOMEROOM_TEACHER_NOT_FOUND"));
    }
    Ok(())
}
