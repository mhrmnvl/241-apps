use service_kit::error::AppError;
use service_kit::pagination::NormalizedPagination;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::context_queries::ContextStructureRow;
use crate::modules::classrooms::domain::roles::{
    ClassroomStructureListFilter, CreateClassroomStructureInput, OfficerIds,
};

const STRUCTURE_SELECT: &str = "
    SELECT
        cst.id, cst.classroom_id, cst.semester_id,
        cst.president_id, cst.vice_president_id, cst.secretary_id, cst.treasurer_id,
        c.grade_id AS c_grade_id, c.academic_year_id AS c_academic_year_id,
        c.code AS c_code, c.name AS c_name, c.capacity AS c_capacity, c.is_active AS c_is_active,
        s.academic_year_id AS s_academic_year_id, s.type_id AS s_type_id,
        s.start_date AS s_start_date, s.end_date AS s_end_date, s.is_active AS s_is_active,
        ay.id AS ay_id, ay.name AS ay_name, ay.is_active AS ay_is_active
    FROM classroom_structures cst
    JOIN classrooms c ON c.id = cst.classroom_id
    JOIN semesters s ON s.id = cst.semester_id
    JOIN academic_years ay ON ay.id = s.academic_year_id
";

pub(crate) async fn list_paged(
    pool: &PgPool,
    filter: &ClassroomStructureListFilter,
    resolved_semester_id: Option<Uuid>,
    page: NormalizedPagination,
) -> Result<(Vec<ContextStructureRow>, i64), AppError> {
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM classroom_structures cst
         JOIN classrooms c ON c.id = cst.classroom_id
         JOIN semesters s ON s.id = cst.semester_id
         JOIN academic_years ay ON ay.id = s.academic_year_id
         WHERE cst.deleted_at IS NULL
           AND c.deleted_at IS NULL
           AND s.deleted_at IS NULL
           AND ay.deleted_at IS NULL
           AND ($1::uuid IS NULL OR cst.classroom_id = $1)
           AND ($2::uuid IS NULL OR cst.semester_id = $2)",
    )
    .bind(filter.classroom_id)
    .bind(resolved_semester_id)
    .fetch_one(pool)
    .await?;

    let sql = format!(
        "{STRUCTURE_SELECT}
         WHERE cst.deleted_at IS NULL
           AND c.deleted_at IS NULL
           AND s.deleted_at IS NULL
           AND ay.deleted_at IS NULL
           AND ($1::uuid IS NULL OR cst.classroom_id = $1)
           AND ($2::uuid IS NULL OR cst.semester_id = $2)
         ORDER BY cst.classroom_id ASC, cst.id ASC
         LIMIT $3 OFFSET $4"
    );
    let rows: Vec<ContextStructureRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(filter.classroom_id)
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
) -> Result<Option<ContextStructureRow>, AppError> {
    let lock_clause = if lock { " FOR UPDATE OF cst" } else { "" };
    let sql = format!(
        "{STRUCTURE_SELECT}
         WHERE cst.id = $1
           AND cst.deleted_at IS NULL
           AND c.deleted_at IS NULL
           AND s.deleted_at IS NULL
           AND ay.deleted_at IS NULL{lock_clause}"
    );
    let row: Option<ContextStructureRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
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
            FROM classroom_structures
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
    input: &CreateClassroomStructureInput,
) -> Result<ContextStructureRow, AppError> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO classroom_structures (
            classroom_id, semester_id,
            president_id, vice_president_id, secretary_id, treasurer_id
         )
         VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
    )
    .bind(input.classroom_id)
    .bind(input.semester_id)
    .bind(input.president_id)
    .bind(input.vice_president_id)
    .bind(input.secretary_id)
    .bind(input.treasurer_id)
    .fetch_one(&mut *pool)
    .await?;
    find_by_id(pool, id, false)
        .await?
        .ok_or_else(|| AppError::not_found("CLASSROOM_STRUCTURE_NOT_FOUND"))
}

pub(crate) async fn update(
    pool: &mut PgConnection,
    id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
    officers: OfficerIds,
) -> Result<ContextStructureRow, AppError> {
    let updated: Option<Uuid> = sqlx::query_scalar(
        "UPDATE classroom_structures
         SET classroom_id = $2,
             semester_id = $3,
             president_id = $4,
             vice_president_id = $5,
             secretary_id = $6,
             treasurer_id = $7
         WHERE id = $1 AND deleted_at IS NULL RETURNING id",
    )
    .bind(id)
    .bind(classroom_id)
    .bind(semester_id)
    .bind(officers.president_id)
    .bind(officers.vice_president_id)
    .bind(officers.secretary_id)
    .bind(officers.treasurer_id)
    .fetch_optional(&mut *pool)
    .await?;
    let updated_id = updated.ok_or_else(|| AppError::not_found("CLASSROOM_STRUCTURE_NOT_FOUND"))?;
    find_by_id(pool, updated_id, false)
        .await?
        .ok_or_else(|| AppError::not_found("CLASSROOM_STRUCTURE_NOT_FOUND"))
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let deleted: Option<Uuid> = sqlx::query_scalar(
        "UPDATE classroom_structures SET deleted_at = now()
         WHERE id = $1 AND deleted_at IS NULL RETURNING id",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    if deleted.is_none() {
        return Err(AppError::not_found("CLASSROOM_STRUCTURE_NOT_FOUND"));
    }
    Ok(())
}
