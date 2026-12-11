use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::{CLASSROOM_DETAIL_SELECT, ClassroomDetailRow, ClassroomSummaryRow};
use crate::modules::classrooms::domain::{
    ClassroomDetailDto, ClassroomSummaryDto, GradeLevelRefDto,
};

#[derive(FromRow)]
struct GradeLevelRow {
    level: i32,
    name: Option<String>,
}

pub(crate) async fn list_active_details(
    pool: &PgPool,
    academic_year_id: Option<Uuid>,
    grade_id: Option<Uuid>,
) -> Result<Vec<ClassroomDetailDto>, AppError> {
    let rows: Vec<ClassroomDetailRow> = sqlx::query_as(
        "SELECT
            c.id, c.code, c.name, c.grade_id, c.academic_year_id, c.capacity,
            g.level AS grade_level, g.name AS grade_name
         FROM classrooms c
         JOIN grades g ON g.id = c.grade_id
         JOIN academic_years ay ON ay.id = c.academic_year_id
         WHERE c.deleted_at IS NULL
           AND c.is_active = true
           AND ay.deleted_at IS NULL
           AND ($1::uuid IS NULL OR c.academic_year_id = $1)
           AND ($2::uuid IS NULL OR c.grade_id = $2)
         ORDER BY g.level ASC, c.code ASC, c.id ASC",
    )
    .bind(academic_year_id)
    .bind(grade_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(ClassroomDetailDto::from).collect())
}

pub(crate) async fn list_active_codes(
    pool: &PgPool,
    academic_year_id: Option<Uuid>,
) -> Result<Vec<String>, AppError> {
    let codes: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT c.code
         FROM classrooms c
         JOIN academic_years ay ON ay.id = c.academic_year_id
         WHERE c.deleted_at IS NULL
           AND c.is_active = true
           AND ay.deleted_at IS NULL
           AND ($1::uuid IS NULL OR c.academic_year_id = $1)
         ORDER BY c.code ASC",
    )
    .bind(academic_year_id)
    .fetch_all(pool)
    .await?;
    Ok(codes)
}

pub(crate) async fn list_grade_levels(
    pool: &PgPool,
    academic_year_id: Option<Uuid>,
) -> Result<Vec<GradeLevelRefDto>, AppError> {
    let rows: Vec<GradeLevelRow> = sqlx::query_as(
        "SELECT DISTINCT ON (g.level) g.level, g.name
         FROM classrooms c
         JOIN academic_years ay ON ay.id = c.academic_year_id
         JOIN grades g ON g.id = c.grade_id
         WHERE c.deleted_at IS NULL
           AND ay.deleted_at IS NULL
           AND ($1::uuid IS NULL OR c.academic_year_id = $1)
         ORDER BY g.level ASC, g.id ASC",
    )
    .bind(academic_year_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| GradeLevelRefDto {
            level: row.level,
            name: row.name,
        })
        .collect())
}

pub(crate) async fn find_by_code(
    pool: &PgPool,
    code: &str,
) -> Result<Option<ClassroomSummaryDto>, AppError> {
    let row: Option<ClassroomSummaryRow> = sqlx::query_as(
        "SELECT c.id, c.code, c.name
         FROM classrooms c
         JOIN academic_years ay ON ay.id = c.academic_year_id
         WHERE LOWER(c.code) = LOWER($1)
           AND c.deleted_at IS NULL
           AND ay.deleted_at IS NULL
         ORDER BY ay.is_active DESC, ay.start_year DESC, c.id ASC
         LIMIT 1",
    )
    .bind(code)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(ClassroomSummaryDto::from))
}

pub(crate) async fn list_details_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<ClassroomDetailDto>, AppError> {
    let sql = format!(
        "{CLASSROOM_DETAIL_SELECT}
         WHERE c.id = ANY($1) AND c.deleted_at IS NULL
         ORDER BY g.level ASC, c.code ASC, c.id ASC"
    );
    let rows: Vec<ClassroomDetailRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(ids)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(ClassroomDetailDto::from).collect())
}

pub(crate) async fn list_details_by_academic_year(
    pool: &PgPool,
    academic_year_id: Uuid,
) -> Result<Vec<ClassroomDetailDto>, AppError> {
    let sql = format!(
        "{CLASSROOM_DETAIL_SELECT}
         WHERE c.academic_year_id = $1 AND c.deleted_at IS NULL
         ORDER BY g.level ASC, c.code ASC, c.id ASC"
    );
    let rows: Vec<ClassroomDetailRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(academic_year_id)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(ClassroomDetailDto::from).collect())
}

pub(crate) async fn find_detail_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ClassroomDetailDto>, AppError> {
    let sql = format!("{CLASSROOM_DETAIL_SELECT} WHERE c.id = $1 AND c.deleted_at IS NULL");
    let row: Option<ClassroomDetailRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(ClassroomDetailDto::from))
}

pub(crate) async fn find_summary_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ClassroomSummaryDto>, AppError> {
    let row: Option<ClassroomSummaryRow> = sqlx::query_as(
        "SELECT id, code, name FROM classrooms WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(ClassroomSummaryDto::from))
}
