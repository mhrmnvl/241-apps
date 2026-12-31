use service_kit::error::AppError;
use service_kit::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::catalog::domain::{BookTitle, normalize_optional, require_non_empty};
use crate::modules::catalog::dto::{
    CreateTitleInput, ListTitlesFilter, PublicTitleDto, UpdateTitleInput,
};
use crate::modules::catalog::repo::{category_repo, public_titles, title_commands, title_queries};

#[derive(Debug, Clone)]
pub struct PagedTitles {
    pub items: Vec<BookTitle>,
    pub total: i64,
}

pub async fn list_titles(
    pool: &PgPool,
    filter: &ListTitlesFilter,
    page: NormalizedPagination,
) -> Result<PagedTitles, AppError> {
    let (items, total) = title_queries::list_paged(pool, filter, page).await?;
    Ok(PagedTitles { items, total })
}

pub(crate) async fn list_public_titles(pool: &PgPool) -> Result<Vec<PublicTitleDto>, AppError> {
    public_titles::list_newest(pool).await
}

pub async fn get_title(pool: &PgPool, id: Uuid) -> Result<BookTitle, AppError> {
    title_queries::find_by_id(pool, id).await
}

pub async fn create_title(
    pool: &PgPool,
    mut input: CreateTitleInput,
) -> Result<BookTitle, AppError> {
    if !category_repo::exists_active(pool, input.category_id).await? {
        return Err(AppError::bad_request("BOOK_CATEGORY_NOT_FOUND"));
    }
    input.title = require_non_empty(&input.title, "bookTitle")?;
    input.author = require_non_empty(&input.author, "bookAuthor")?;
    input.publisher = normalize_optional(input.publisher);
    input.isbn = normalize_optional(input.isbn);
    input.ddc_code = normalize_optional(input.ddc_code);
    input.shelf_location = normalize_optional(input.shelf_location);
    input.language = normalize_optional(input.language);
    input.description = normalize_optional(input.description);
    let id = title_commands::insert(pool, &input).await?;
    title_queries::find_by_id(pool, id).await
}

pub async fn update_title(
    pool: &PgPool,
    id: Uuid,
    mut input: UpdateTitleInput,
) -> Result<BookTitle, AppError> {
    if let Some(category_id) = input.category_id
        && !category_repo::exists_active(pool, category_id).await?
    {
        return Err(AppError::bad_request("BOOK_CATEGORY_NOT_FOUND"));
    }
    if let Some(title) = input.title {
        input.title = Some(require_non_empty(&title, "bookTitle")?);
    }
    if let Some(author) = input.author {
        input.author = Some(require_non_empty(&author, "bookAuthor")?);
    }
    input.publisher = input.publisher.normalize();
    input.isbn = input.isbn.normalize();
    input.ddc_code = input.ddc_code.normalize();
    input.shelf_location = input.shelf_location.normalize();
    input.language = normalize_optional(input.language);
    input.description = input.description.normalize();
    title_commands::update(pool, id, &input).await?;
    title_queries::find_by_id(pool, id).await
}

pub async fn delete_title(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    title_commands::soft_delete(pool, id).await
}
