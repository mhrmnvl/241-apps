use std::collections::HashMap;

use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use super::{SEMESTER_DETAIL_SELECT, SemesterCountRow, SemesterDetailRow};
use crate::modules::semesters::domain::{
    SemesterContextDto, SemesterDto, SemesterListFilter, SemesterSummaryDto,
};

fn search_pattern(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("%{value}%"))
}

async fn find_row_by_id(pool: &PgPool, id: Uuid) -> Result<Option<SemesterDetailRow>, AppError> {
    let sql = format!("{SEMESTER_DETAIL_SELECT} WHERE s.id = $1 AND s.deleted_at IS NULL");
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

pub(crate) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<SemesterDto, AppError> {
    let row = find_row_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Semester tidak ditemukan"))?;
    Ok(SemesterDto::from(row))
}

pub(crate) async fn find_context_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<SemesterContextDto>, AppError> {
    Ok(find_row_by_id(pool, id)
        .await?
        .map(SemesterContextDto::from))
}

pub(crate) async fn find_summary_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<SemesterSummaryDto>, AppError> {
    Ok(find_row_by_id(pool, id)
        .await?
        .map(SemesterSummaryDto::from))
}

pub(crate) async fn find_active_context(
    pool: &PgPool,
) -> Result<Option<SemesterContextDto>, AppError> {
    let sql = format!(
        "{SEMESTER_DETAIL_SELECT}
         WHERE s.is_active = true AND s.deleted_at IS NULL AND ay.deleted_at IS NULL
         LIMIT 1"
    );
    let row: Option<SemesterDetailRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .fetch_optional(pool)
        .await?;
    Ok(row.map(SemesterContextDto::from))
}

pub(crate) async fn list_all_contexts(pool: &PgPool) -> Result<Vec<SemesterContextDto>, AppError> {
    let sql = format!(
        "{SEMESTER_DETAIL_SELECT}
         WHERE s.deleted_at IS NULL AND ay.deleted_at IS NULL
         ORDER BY ay.name DESC, st.sequence DESC, s.id ASC"
    );
    let rows: Vec<SemesterDetailRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(SemesterContextDto::from).collect())
}

pub(crate) async fn list_contexts_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<SemesterContextDto>, AppError> {
    let sql = format!(
        "{SEMESTER_DETAIL_SELECT}
         WHERE s.id = ANY($1) AND s.deleted_at IS NULL
         ORDER BY ay.name DESC, st.sequence DESC, s.id ASC"
    );
    let rows: Vec<SemesterDetailRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(ids)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(SemesterContextDto::from).collect())
}

pub(crate) async fn list_contexts_by_academic_year(
    pool: &PgPool,
    academic_year_id: Uuid,
) -> Result<Vec<SemesterContextDto>, AppError> {
    let sql = format!(
        "{SEMESTER_DETAIL_SELECT}
         WHERE s.academic_year_id = $1 AND s.deleted_at IS NULL AND ay.deleted_at IS NULL
         ORDER BY st.sequence DESC, st.name ASC, s.id ASC"
    );
    let rows: Vec<SemesterDetailRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(academic_year_id)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(SemesterContextDto::from).collect())
}

pub(crate) async fn list_paged(
    pool: &PgPool,
    filter: &SemesterListFilter<'_>,
    page: NormalizedPagination,
) -> Result<(Vec<SemesterDto>, i64), AppError> {
    let pattern = search_pattern(filter.search);
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM semesters s
         JOIN academic_years ay ON ay.id = s.academic_year_id
         WHERE s.deleted_at IS NULL
           AND ay.deleted_at IS NULL
           AND ($1::text IS NULL OR ay.name ILIKE $1)
           AND ($2::uuid IS NULL OR s.academic_year_id = $2)
           AND ($3::bool IS NULL OR s.is_active = $3)",
    )
    .bind(&pattern)
    .bind(filter.academic_year_id)
    .bind(filter.is_active)
    .fetch_one(pool)
    .await?;

    let sql = format!(
        "{SEMESTER_DETAIL_SELECT}
         WHERE s.deleted_at IS NULL
           AND ay.deleted_at IS NULL
           AND ($1::text IS NULL OR ay.name ILIKE $1)
           AND ($2::uuid IS NULL OR s.academic_year_id = $2)
           AND ($3::bool IS NULL OR s.is_active = $3)
         ORDER BY ay.name DESC, st.sequence ASC, st.name ASC, s.id ASC
         LIMIT $4 OFFSET $5"
    );
    let rows: Vec<SemesterDetailRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(&pattern)
        .bind(filter.academic_year_id)
        .bind(filter.is_active)
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;

    Ok((rows.into_iter().map(SemesterDto::from).collect(), total))
}

pub(crate) async fn count_teaching_assignments_by_semesters(
    pool: &PgPool,
    semester_ids: &[Uuid],
) -> Result<HashMap<Uuid, i64>, AppError> {
    let rows: Vec<SemesterCountRow> = sqlx::query_as(
        "SELECT semester_id, COUNT(*) AS count
         FROM teaching_assignments
         WHERE semester_id = ANY($1) AND deleted_at IS NULL
         GROUP BY semester_id",
    )
    .bind(semester_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|r| (r.semester_id, r.count)).collect())
}

pub(crate) async fn find_academic_year_is_active(
    pool: &PgPool,
    academic_year_id: Uuid,
) -> Result<Option<bool>, AppError> {
    let active: Option<bool> = sqlx::query_scalar(
        "SELECT is_active FROM academic_years WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(academic_year_id)
    .fetch_optional(pool)
    .await?;
    Ok(active)
}

pub(crate) async fn semester_type_exists(pool: &PgPool, type_id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM semester_types WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(type_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(crate) async fn has_duplicate_year_type(
    pool: &PgPool,
    academic_year_id: Uuid,
    type_id: Uuid,
    exclude_id: Option<Uuid>,
) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1
             FROM semesters
             WHERE academic_year_id = $1
               AND type_id = $2
               AND deleted_at IS NULL
               AND ($3::uuid IS NULL OR id <> $3)
         )",
    )
    .bind(academic_year_id)
    .bind(type_id)
    .bind(exclude_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}
