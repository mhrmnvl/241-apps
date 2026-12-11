use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use super::{CLASSROOM_JOINED_SELECT, ClassroomJoinedRow, SupervisorRow};
use crate::modules::classrooms::domain::{ClassroomDto, ClassroomListFilter};

fn search_pattern(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("%{value}%"))
}

pub(crate) async fn find_by_id_optional(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ClassroomDto>, AppError> {
    let sql = format!("{CLASSROOM_JOINED_SELECT} WHERE c.id = $1 AND c.deleted_at IS NULL");
    let row: Option<ClassroomJoinedRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(ClassroomDto::from))
}

pub(crate) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<ClassroomDto, AppError> {
    find_by_id_optional(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Kelas tidak ditemukan"))
}

pub(crate) async fn list_paged(
    pool: &PgPool,
    filter: &ClassroomListFilter<'_>,
    resolved_academic_year_id: Option<Uuid>,
    page: NormalizedPagination,
) -> Result<(Vec<ClassroomDto>, i64), AppError> {
    let pattern = search_pattern(filter.search);
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM classrooms c
         JOIN academic_years ay ON ay.id = c.academic_year_id
         WHERE c.deleted_at IS NULL
           AND ay.deleted_at IS NULL
           AND ($1::uuid IS NULL OR c.academic_year_id = $1)
           AND ($2::uuid IS NULL OR c.grade_id = $2)
           AND ($3::bool IS NULL OR c.is_active = $3)
           AND ($4::text IS NULL OR c.code ILIKE $4 OR COALESCE(c.name, '') ILIKE $4)",
    )
    .bind(resolved_academic_year_id)
    .bind(filter.grade_id)
    .bind(filter.is_active)
    .bind(&pattern)
    .fetch_one(pool)
    .await?;

    let sql = format!(
        "{CLASSROOM_JOINED_SELECT}
         WHERE c.deleted_at IS NULL
           AND ay.deleted_at IS NULL
           AND ($1::uuid IS NULL OR c.academic_year_id = $1)
           AND ($2::uuid IS NULL OR c.grade_id = $2)
           AND ($3::bool IS NULL OR c.is_active = $3)
           AND ($4::text IS NULL OR c.code ILIKE $4 OR COALESCE(c.name, '') ILIKE $4)
         ORDER BY g.level ASC, c.code ASC, c.id ASC
         LIMIT $5 OFFSET $6"
    );
    let rows: Vec<ClassroomJoinedRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(resolved_academic_year_id)
        .bind(filter.grade_id)
        .bind(filter.is_active)
        .bind(&pattern)
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;

    Ok((rows.into_iter().map(ClassroomDto::from).collect(), total))
}

pub(crate) async fn list_supervisors_for_classrooms(
    pool: &PgPool,
    classroom_ids: &[Uuid],
    semester_id: Uuid,
) -> Result<Vec<SupervisorRow>, AppError> {
    if classroom_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<SupervisorRow> = sqlx::query_as(
        "SELECT DISTINCT ON (classroom_id) id, classroom_id, employee_id, semester_id
         FROM classroom_supervisors
         WHERE classroom_id = ANY($1)
           AND semester_id = $2
           AND deleted_at IS NULL
         ORDER BY classroom_id, id ASC",
    )
    .bind(classroom_ids)
    .bind(semester_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub(crate) async fn academic_year_exists(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM academic_years WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(crate) async fn grade_exists(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM grades WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(crate) async fn has_duplicate_year_code(
    pool: &PgPool,
    academic_year_id: Uuid,
    code: &str,
    exclude_id: Option<Uuid>,
) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM classrooms
            WHERE academic_year_id = $1
              AND code = $2
              AND deleted_at IS NULL
              AND ($3::uuid IS NULL OR id <> $3)
        )",
    )
    .bind(academic_year_id)
    .bind(code)
    .bind(exclude_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(crate) async fn count_teaching_assignments(
    pool: &PgPool,
    classroom_id: Uuid,
) -> Result<i64, AppError> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM teaching_assignments WHERE classroom_id = $1 AND deleted_at IS NULL",
    )
    .bind(classroom_id)
    .fetch_one(pool)
    .await?;
    Ok(count)
}

pub(crate) async fn live_classroom_exists(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1
            FROM classrooms c
            JOIN academic_years ay ON ay.id = c.academic_year_id
            WHERE c.id = $1
              AND c.deleted_at IS NULL
              AND ay.deleted_at IS NULL
        )",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(crate) async fn live_semester_exists(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1
            FROM semesters s
            JOIN academic_years ay ON ay.id = s.academic_year_id
            WHERE s.id = $1
              AND s.deleted_at IS NULL
              AND ay.deleted_at IS NULL
        )",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}
