use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::subjects::domain::{
    SubjectDto, SubjectRecordDto, SubjectSummaryDto, ValidatedCreateSubject, ValidatedUpdateSubject,
};

#[derive(FromRow)]
struct SubjectRow {
    id: Uuid,
    code: Option<String>,
    name: String,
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

fn search_pattern(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("%{value}%"))
}

pub(crate) async fn find_record_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<SubjectRecordDto, AppError> {
    let row: Option<SubjectRow> =
        sqlx::query_as("SELECT id, code, name FROM subjects WHERE id = $1 AND deleted_at IS NULL")
            .bind(id)
            .fetch_optional(pool)
            .await?;
    row.map(SubjectRow::into_record)
        .ok_or_else(|| AppError::not_found("Mata pelajaran tidak ditemukan"))
}

pub(crate) async fn list_paged(
    pool: &PgPool,
    search: Option<&str>,
    page: NormalizedPagination,
) -> Result<(Vec<SubjectDto>, i64), AppError> {
    let pattern = search_pattern(search);
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM subjects WHERE deleted_at IS NULL
         AND ($1::text IS NULL OR name ILIKE $1 OR COALESCE(code, '') ILIKE $1)",
    )
    .bind(&pattern)
    .fetch_one(pool)
    .await?;
    let rows: Vec<SubjectRow> = sqlx::query_as(
        "SELECT id, code, name FROM subjects WHERE deleted_at IS NULL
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
        "SELECT id, code, name FROM subjects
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
         WHERE ta.subject_id = ANY($1) AND ta.semester_id = $2
           AND ta.deleted_at IS NULL AND c.deleted_at IS NULL
         ORDER BY c.name ASC, ta.id ASC",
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

pub(crate) async fn insert(
    pool: &PgPool,
    input: &ValidatedCreateSubject,
) -> Result<SubjectRecordDto, AppError> {
    let row: SubjectRow = sqlx::query_as(
        "INSERT INTO subjects (name, code) VALUES ($1, $2) RETURNING id, code, name",
    )
    .bind(&input.name)
    .bind(&input.code)
    .fetch_one(pool)
    .await?;
    Ok(row.into_record())
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &ValidatedUpdateSubject,
) -> Result<SubjectRecordDto, AppError> {
    let row: Option<SubjectRow> = sqlx::query_as(
        "UPDATE subjects SET name = COALESCE($2, name),
            code = CASE WHEN $3 THEN $4 ELSE code END
         WHERE id = $1 AND deleted_at IS NULL RETURNING id, code, name",
    )
    .bind(id)
    .bind(&input.name)
    .bind(input.code.is_changed())
    .bind(input.code.value().map(String::as_str))
    .fetch_optional(pool)
    .await?;
    row.map(SubjectRow::into_record)
        .ok_or_else(|| AppError::not_found("Mata pelajaran tidak ditemukan"))
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let deleted: Option<Uuid> = sqlx::query_scalar(
        "UPDATE subjects SET deleted_at = now() WHERE id = $1 AND deleted_at IS NULL RETURNING id",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    if deleted.is_none() {
        return Err(AppError::not_found("Mata pelajaran tidak ditemukan"));
    }
    Ok(())
}
