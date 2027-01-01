use service_kit::error::AppError;
use service_kit::pagination::NormalizedPagination;
use service_kit::sql::contains_pattern;
use sqlx::PgPool;
use uuid::Uuid;

use super::{CLASSROOM_JOINED_SELECT, ClassroomJoinedRow, SupervisorRow};
use crate::modules::classrooms::domain::{ClassroomDto, ClassroomListFilter};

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
        .ok_or_else(|| AppError::not_found("CLASSROOM_NOT_FOUND"))
}

pub(crate) async fn list_paged(
    pool: &PgPool,
    filter: &ClassroomListFilter<'_>,
    resolved_academic_year_id: Option<Uuid>,
    page: NormalizedPagination,
) -> Result<(Vec<ClassroomDto>, i64), AppError> {
    let pattern = contains_pattern(filter.search);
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
         ORDER BY g.level ASC, length(c.code) ASC, c.code ASC, c.id ASC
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
) -> Result<Vec<SupervisorRow>, AppError> {
    if classroom_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<SupervisorRow> = sqlx::query_as(
        "SELECT DISTINCT ON (sv.classroom_id) sv.id, sv.classroom_id, sv.employee_id, sv.semester_id
         FROM classrooms c
         JOIN LATERAL (
             SELECT s.id FROM semesters s JOIN semester_types st ON st.id = s.type_id
             WHERE s.academic_year_id = c.academic_year_id
               AND s.deleted_at IS NULL AND st.deleted_at IS NULL
             ORDER BY s.is_active DESC, st.sequence ASC, s.id ASC LIMIT 1
         ) term ON true
         JOIN classroom_supervisors sv ON sv.classroom_id = c.id AND sv.semester_id = term.id
         WHERE c.id = ANY($1) AND sv.deleted_at IS NULL
         ORDER BY sv.classroom_id, sv.id ASC",
    )
    .bind(classroom_ids)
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

pub(crate) async fn check_role_period(
    conn: &mut sqlx::PgConnection,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<(), AppError> {
    let (class_year, semester_year): (Option<Uuid>, Option<Uuid>) = sqlx::query_as(
        "SELECT (SELECT c.academic_year_id FROM classrooms c
                 JOIN academic_years y ON y.id = c.academic_year_id
                 WHERE c.id = $1 AND c.deleted_at IS NULL AND y.deleted_at IS NULL FOR SHARE OF c),
                (SELECT s.academic_year_id FROM semesters s
                 JOIN academic_years y ON y.id = s.academic_year_id
                 WHERE s.id = $2 AND s.deleted_at IS NULL AND y.deleted_at IS NULL FOR SHARE OF s)",
    )
    .bind(classroom_id)
    .bind(semester_id)
    .fetch_one(conn)
    .await?;
    let class_year = class_year.ok_or_else(|| AppError::not_found("CLASSROOM_NOT_FOUND"))?;
    let semester_year = semester_year.ok_or_else(|| AppError::not_found("SEMESTER_NOT_FOUND"))?;
    if class_year != semester_year {
        return Err(AppError::bad_request("CLASSROOM_AND_SEMESTER_YEAR_DIFFER"));
    }
    Ok(())
}
