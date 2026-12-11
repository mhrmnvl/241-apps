use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::catalog::domain::BookCategory;

#[derive(FromRow)]
struct CategoryRow {
    id: Uuid,
    code: String,
    name: String,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl From<CategoryRow> for BookCategory {
    fn from(row: CategoryRow) -> Self {
        Self {
            id: row.id,
            code: row.code,
            name: row.name,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        }
    }
}

pub(crate) async fn list_all(pool: &PgPool) -> Result<Vec<BookCategory>, AppError> {
    let rows: Vec<CategoryRow> = sqlx::query_as(
        "SELECT id, code, name, created_at, updated_at
         FROM book_categories
         WHERE deleted_at IS NULL
         ORDER BY code ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(BookCategory::from).collect())
}

pub(crate) async fn insert(
    pool: &PgPool,
    code: &str,
    name: &str,
) -> Result<BookCategory, AppError> {
    let row: CategoryRow = sqlx::query_as(
        "INSERT INTO book_categories (code, name)
         VALUES ($1, $2)
         RETURNING id, code, name, created_at, updated_at",
    )
    .bind(code)
    .bind(name)
    .fetch_one(pool)
    .await?;
    Ok(BookCategory::from(row))
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    code: Option<&str>,
    name: Option<&str>,
) -> Result<BookCategory, AppError> {
    let row: CategoryRow = sqlx::query_as(
        "UPDATE book_categories
         SET code = COALESCE($2, code),
             name = COALESCE($3, name),
             updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id, code, name, created_at, updated_at",
    )
    .bind(id)
    .bind(code)
    .bind(name)
    .fetch_one(pool)
    .await?;
    Ok(BookCategory::from(row))
}

pub(crate) async fn exists_active(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM book_categories WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let affected = sqlx::query(
        "UPDATE book_categories
         SET deleted_at = now(), updated_at = now()
         WHERE id = $1
           AND deleted_at IS NULL
           AND NOT EXISTS (
               SELECT 1 FROM book_titles
               WHERE category_id = $1 AND deleted_at IS NULL
           )",
    )
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if affected == 0 {
        let in_use: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM book_titles WHERE category_id = $1 AND deleted_at IS NULL)",
        )
        .bind(id)
        .fetch_one(pool)
        .await?;
        if in_use {
            return Err(AppError::conflict(
                "CATEGORY_IN_USE",
                "Kategori masih dipakai oleh judul buku aktif",
            ));
        }
        return Err(AppError::not_found("Kategori buku tidak ditemukan"));
    }
    Ok(())
}
