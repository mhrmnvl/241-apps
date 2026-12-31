pub(crate) mod commands;

use service_kit::error::AppError;
use service_kit::pagination::NormalizedPagination;
use service_kit::sql::contains_pattern;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::subjects::domain::{SubjectDto, SubjectRecordDto, SubjectSummaryDto};

#[derive(FromRow)]
struct SubjectRow {
    id: Uuid,
    code: Option<String>,
    name: String,
    group_id: Option<Uuid>,
    sort_order: i32,
}

#[derive(FromRow)]
pub(crate) struct ActiveAssignmentRow {
    pub id: Uuid,
    pub subject_id: Uuid,
    pub employee_id: Uuid,
    pub classroom_id: Uuid,
    pub classroom_name: Option<String>,
}

impl SubjectRow {
    fn into_record(self) -> SubjectRecordDto {
        SubjectRecordDto {
            id: self.id,
            code: self.code,
            name: self.name,
            group_id: self.group_id,
            sort_order: self.sort_order,
        }
    }

    fn into_summary(self) -> SubjectSummaryDto {
        SubjectSummaryDto {
            id: self.id,
            name: self.name,
            code: self.code,
        }
    }
}

pub(crate) async fn find_record_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<SubjectRecordDto, AppError> {
    let row: Option<SubjectRow> = sqlx::query_as(
        "SELECT id, code, name, group_id, sort_order FROM subjects
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.map(SubjectRow::into_record)
        .ok_or_else(|| AppError::not_found("SUBJECT_NOT_FOUND"))
}

pub(crate) async fn list_paged(
    pool: &PgPool,
    search: Option<&str>,
    page: NormalizedPagination,
) -> Result<(Vec<SubjectDto>, i64), AppError> {
    let pattern = contains_pattern(search);
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM subjects WHERE deleted_at IS NULL
         AND ($1::text IS NULL OR name ILIKE $1 OR COALESCE(code, '') ILIKE $1)",
    )
    .bind(&pattern)
    .fetch_one(pool)
    .await?;
    let rows: Vec<SubjectRow> = sqlx::query_as(
        "SELECT id, code, name, group_id, sort_order FROM subjects WHERE deleted_at IS NULL
         AND ($1::text IS NULL OR name ILIKE $1 OR COALESCE(code, '') ILIKE $1)
         ORDER BY name ASC, id ASC LIMIT $2 OFFSET $3",
    )
    .bind(&pattern)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(pool)
    .await?;
    let items = rows
        .into_iter()
        .map(|row| SubjectDto::from_record(row.into_record()))
        .collect();
    Ok((items, total))
}

pub(crate) async fn list_summaries_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<SubjectSummaryDto>, AppError> {
    let rows: Vec<SubjectRow> = sqlx::query_as(
        "SELECT id, code, name, group_id, sort_order FROM subjects
         WHERE id = ANY($1) AND deleted_at IS NULL ORDER BY name ASC, id ASC",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(SubjectRow::into_summary).collect())
}

pub(crate) async fn list_active_assignments_for_subjects(
    pool: &PgPool,
    subject_ids: &[Uuid],
    semester_id: Uuid,
) -> Result<Vec<ActiveAssignmentRow>, AppError> {
    if subject_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<ActiveAssignmentRow> = sqlx::query_as(
        "SELECT ta.id, ta.subject_id, ta.employee_id,
                c.id AS classroom_id, c.name AS classroom_name
         FROM teaching_assignments ta
         JOIN classrooms c ON c.id = ta.classroom_id
         JOIN grades g ON g.id = c.grade_id
         WHERE ta.subject_id = ANY($1) AND ta.semester_id = $2
           AND ta.deleted_at IS NULL AND c.deleted_at IS NULL
         ORDER BY g.level ASC, length(c.code) ASC, c.code ASC, ta.id ASC",
    )
    .bind(subject_ids)
    .bind(semester_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub(crate) async fn has_duplicate_name(
    pool: &PgPool,
    name: &str,
    exclude_id: Option<Uuid>,
) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM subjects WHERE name = $1
         AND deleted_at IS NULL AND ($2::uuid IS NULL OR id <> $2))",
    )
    .bind(name)
    .bind(exclude_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(crate) async fn has_duplicate_code(
    pool: &PgPool,
    code: &str,
    exclude_id: Option<Uuid>,
) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM subjects WHERE code = $1
         AND deleted_at IS NULL AND ($2::uuid IS NULL OR id <> $2))",
    )
    .bind(code)
    .bind(exclude_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}
