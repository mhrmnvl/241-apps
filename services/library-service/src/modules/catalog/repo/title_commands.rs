use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::catalog::use_cases::manage_titles::{CreateTitleInput, UpdateTitleInput};

pub(crate) async fn insert(pool: &PgPool, input: &CreateTitleInput) -> Result<Uuid, AppError> {
    let language = input.language.as_deref().unwrap_or("id");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO book_titles
            (category_id, title, author, publisher, publish_year, isbn, ddc_code, shelf_location, language, description)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         RETURNING id",
    )
    .bind(input.category_id)
    .bind(&input.title)
    .bind(&input.author)
    .bind(&input.publisher)
    .bind(input.publish_year)
    .bind(&input.isbn)
    .bind(&input.ddc_code)
    .bind(&input.shelf_location)
    .bind(language)
    .bind(&input.description)
    .fetch_one(pool)
    .await?;
    Ok(id)
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &UpdateTitleInput,
) -> Result<(), AppError> {
    let affected = sqlx::query(
        "UPDATE book_titles
         SET category_id = COALESCE($2, category_id),
             title = COALESCE($3, title),
             author = COALESCE($4, author),
             publisher = CASE WHEN $5 THEN $6 ELSE publisher END,
             publish_year = CASE WHEN $7 THEN $8 ELSE publish_year END,
             isbn = CASE WHEN $9 THEN $10 ELSE isbn END,
             ddc_code = CASE WHEN $11 THEN $12 ELSE ddc_code END,
             shelf_location = CASE WHEN $13 THEN $14 ELSE shelf_location END,
             language = COALESCE($15, language),
             description = CASE WHEN $16 THEN $17 ELSE description END,
             updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(input.category_id)
    .bind(&input.title)
    .bind(&input.author)
    .bind(input.publisher.is_changed())
    .bind(input.publisher.value())
    .bind(input.publish_year.is_changed())
    .bind(input.publish_year.value().copied())
    .bind(input.isbn.is_changed())
    .bind(input.isbn.value())
    .bind(input.ddc_code.is_changed())
    .bind(input.ddc_code.value())
    .bind(input.shelf_location.is_changed())
    .bind(input.shelf_location.value())
    .bind(&input.language)
    .bind(input.description.is_changed())
    .bind(input.description.value())
    .execute(pool)
    .await?
    .rows_affected();
    if affected == 0 {
        return Err(AppError::not_found("Judul buku tidak ditemukan"));
    }
    Ok(())
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let affected = sqlx::query(
        "UPDATE book_titles
         SET deleted_at = now(), updated_at = now()
         WHERE id = $1
           AND deleted_at IS NULL
           AND NOT EXISTS (
               SELECT 1 FROM book_copies
               WHERE title_id = $1 AND deleted_at IS NULL
           )",
    )
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if affected == 0 {
        let has_copies: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM book_copies WHERE title_id = $1 AND deleted_at IS NULL)",
        )
        .bind(id)
        .fetch_one(pool)
        .await?;
        if has_copies {
            return Err(AppError::conflict(
                "TITLE_HAS_COPIES",
                "Judul buku masih memiliki eksemplar aktif",
            ));
        }
        return Err(AppError::not_found("Judul buku tidak ditemukan"));
    }
    Ok(())
}
