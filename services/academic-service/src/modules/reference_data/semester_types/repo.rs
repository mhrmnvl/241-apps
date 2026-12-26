use service_kit::error::AppError;
use service_kit::pagination::NormalizedPagination;
use service_kit::sql::contains_pattern;
use service_kit::stored_as_text;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::domain::{
    CreateSemesterTypeInput, DEFAULT_SEQUENCE, SemesterTypeCode, SemesterTypeDto,
    UpdateSemesterTypeInput,
};

stored_as_text!(SemesterTypeCode);

#[derive(FromRow)]
struct SemesterTypeRow {
    id: Uuid,
    code: SemesterTypeCode,
    name: String,
    sequence: i32,
    is_active: bool,
}

impl From<SemesterTypeRow> for SemesterTypeDto {
    fn from(row: SemesterTypeRow) -> Self {
        Self {
            id: row.id,
            code: row.code,
            name: row.name,
            sequence: row.sequence,
            is_active: row.is_active,
        }
    }
}

pub(super) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<SemesterTypeDto, AppError> {
    let row: Option<SemesterTypeRow> = sqlx::query_as(
        "SELECT id, code, name, sequence, is_active
         FROM semester_types
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("SEMESTER_TYPE_NOT_FOUND"))?;
    Ok(SemesterTypeDto::from(row))
}

pub(super) async fn list_paged(
    pool: &PgPool,
    search: Option<&str>,
    is_active: Option<bool>,
    page: NormalizedPagination,
) -> Result<(Vec<SemesterTypeDto>, i64), AppError> {
    let pattern = contains_pattern(search);
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM semester_types
         WHERE deleted_at IS NULL
           AND ($1::bool IS NULL OR is_active = $1)
           AND ($2::text IS NULL OR name ILIKE $2)",
    )
    .bind(is_active)
    .bind(&pattern)
    .fetch_one(pool)
    .await?;

    let rows: Vec<SemesterTypeRow> = sqlx::query_as(
        "SELECT id, code, name, sequence, is_active
         FROM semester_types
         WHERE deleted_at IS NULL
           AND ($1::bool IS NULL OR is_active = $1)
           AND ($2::text IS NULL OR name ILIKE $2)
         ORDER BY sequence ASC, name ASC, id ASC
         LIMIT $3 OFFSET $4",
    )
    .bind(is_active)
    .bind(&pattern)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(pool)
    .await?;

    Ok((rows.into_iter().map(SemesterTypeDto::from).collect(), total))
}

pub(super) async fn insert(
    pool: &PgPool,
    input: &CreateSemesterTypeInput,
) -> Result<SemesterTypeDto, AppError> {
    let row: SemesterTypeRow = sqlx::query_as(
        "INSERT INTO semester_types (code, name, sequence, is_active)
         VALUES ($1, $2, $3, $4)
         RETURNING id, code, name, sequence, is_active",
    )
    .bind(input.code)
    .bind(&input.name)
    .bind(input.sequence.unwrap_or(DEFAULT_SEQUENCE))
    .bind(input.is_active.unwrap_or(true))
    .fetch_one(pool)
    .await?;
    Ok(SemesterTypeDto::from(row))
}

pub(super) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &UpdateSemesterTypeInput,
) -> Result<SemesterTypeDto, AppError> {
    let row: Option<SemesterTypeRow> = sqlx::query_as(
        "UPDATE semester_types
         SET name = COALESCE($2, name),
             sequence = COALESCE($3, sequence),
             is_active = COALESCE($4, is_active),
             code = COALESCE($5, code)
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id, code, name, sequence, is_active",
    )
    .bind(id)
    .bind(&input.name)
    .bind(input.sequence)
    .bind(input.is_active)
    .bind(input.code)
    .fetch_optional(pool)
    .await?;
    let row = row.ok_or_else(|| AppError::not_found("SEMESTER_TYPE_NOT_FOUND"))?;
    Ok(SemesterTypeDto::from(row))
}

pub(super) async fn has_active_semesters(pool: &PgPool, type_id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM semesters WHERE type_id = $1 AND deleted_at IS NULL
         )",
    )
    .bind(type_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(super) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let affected = sqlx::query(
        "UPDATE semester_types
         SET deleted_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if affected == 0 {
        return Err(AppError::not_found("SEMESTER_TYPE_NOT_FOUND"));
    }
    Ok(())
}
