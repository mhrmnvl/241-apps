use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::catalog::domain::{AcquisitionSource, BookCopy, CopyCondition, CopyStatus};
use crate::modules::catalog::use_cases::manage_copies::{CreateCopyInput, UpdateCopyInput};

#[derive(FromRow)]
struct CopyRow {
    id: Uuid,
    title_id: Uuid,
    copy_code: String,
    condition: String,
    status: String,
    acquisition_source: String,
    acquired_at: Option<jiff_sqlx::Date>,
    notes: Option<String>,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl TryFrom<CopyRow> for BookCopy {
    type Error = AppError;

    fn try_from(row: CopyRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            title_id: row.title_id,
            copy_code: row.copy_code,
            condition: CopyCondition::from_db(&row.condition)?,
            status: CopyStatus::from_db(&row.status)?,
            acquisition_source: AcquisitionSource::from_db(&row.acquisition_source)?,
            acquired_at: row.acquired_at.map(jiff_sqlx::Date::to_jiff),
            notes: row.notes,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        })
    }
}

pub(crate) async fn list_by_title(
    pool: &PgPool,
    title_id: Uuid,
) -> Result<Vec<BookCopy>, AppError> {
    let rows: Vec<CopyRow> = sqlx::query_as(
        "SELECT id, title_id, copy_code, condition, status, acquisition_source,
                acquired_at, notes, created_at, updated_at
         FROM book_copies
         WHERE title_id = $1 AND deleted_at IS NULL
         ORDER BY copy_code ASC, id ASC",
    )
    .bind(title_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(BookCopy::try_from).collect()
}

pub(crate) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<BookCopy, AppError> {
    let row: CopyRow = sqlx::query_as(
        "SELECT id, title_id, copy_code, condition, status, acquisition_source,
                acquired_at, notes, created_at, updated_at
         FROM book_copies
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    BookCopy::try_from(row)
}

pub(crate) async fn find_by_code(pool: &PgPool, copy_code: &str) -> Result<BookCopy, AppError> {
    let row: CopyRow = sqlx::query_as(
        "SELECT id, title_id, copy_code, condition, status, acquisition_source,
                acquired_at, notes, created_at, updated_at
         FROM book_copies
         WHERE copy_code = $1 AND deleted_at IS NULL",
    )
    .bind(copy_code)
    .fetch_one(pool)
    .await?;
    BookCopy::try_from(row)
}

pub(crate) async fn insert(
    pool: &PgPool,
    title_id: Uuid,
    input: &CreateCopyInput,
) -> Result<BookCopy, AppError> {
    let initial_status = match input.condition {
        CopyCondition::Good => CopyStatus::Available,
        CopyCondition::Damaged => CopyStatus::Maintenance,
        CopyCondition::Lost => CopyStatus::Retired,
    };
    let row: CopyRow = sqlx::query_as(
        "INSERT INTO book_copies
            (title_id, copy_code, condition, status, acquisition_source, acquired_at, notes)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING id, title_id, copy_code, condition, status, acquisition_source,
                   acquired_at, notes, created_at, updated_at",
    )
    .bind(title_id)
    .bind(&input.copy_code)
    .bind(input.condition.as_db())
    .bind(initial_status.as_db())
    .bind(input.acquisition_source.as_db())
    .bind(input.acquired_at.map(ToSqlx::to_sqlx))
    .bind(&input.notes)
    .fetch_one(pool)
    .await?;
    BookCopy::try_from(row)
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &UpdateCopyInput,
) -> Result<BookCopy, AppError> {
    let row: Option<CopyRow> = sqlx::query_as(
        "UPDATE book_copies
         SET condition = COALESCE($2, condition),
             status = COALESCE($3, status),
             notes = CASE WHEN $4 THEN $5 ELSE notes END,
             updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL AND status <> 'BORROWED'
         RETURNING id, title_id, copy_code, condition, status, acquisition_source,
                   acquired_at, notes, created_at, updated_at",
    )
    .bind(id)
    .bind(input.condition.map(CopyCondition::as_db))
    .bind(input.status.map(CopyStatus::as_db))
    .bind(input.notes.is_changed())
    .bind(input.notes.value())
    .fetch_optional(pool)
    .await?;
    let row = row.ok_or_else(|| {
        AppError::conflict(
            "COPY_BORROWED_OR_MISSING",
            "Eksemplar sedang dipinjam atau tidak ditemukan",
        )
    })?;
    BookCopy::try_from(row)
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let affected = sqlx::query(
        "UPDATE book_copies
         SET deleted_at = now(), updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL AND status <> 'BORROWED'",
    )
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if affected == 0 {
        return Err(AppError::conflict(
            "COPY_BORROWED_OR_MISSING",
            "Eksemplar sedang dipinjam atau tidak ditemukan",
        ));
    }
    Ok(())
}
