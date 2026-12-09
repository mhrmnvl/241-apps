use platform_core::error::AppError;
use platform_core::pagination::{NormalizedPagination, SortOrder};
use platform_core::patch::PatchField;
use serde::Deserialize;
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::catalog::domain::{
    BookTitle, TitleSortBy, normalize_optional, require_non_empty,
};
use crate::modules::catalog::repo::{category_repo, title_commands, title_queries};

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateTitleInput {
    pub category_id: Uuid,
    pub title: String,
    pub author: String,
    pub publisher: Option<String>,
    pub publish_year: Option<i16>,
    pub isbn: Option<String>,
    pub ddc_code: Option<String>,
    pub shelf_location: Option<String>,
    pub language: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTitleInput {
    pub category_id: Option<Uuid>,
    pub title: Option<String>,
    pub author: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub publisher: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<i16>)]
    pub publish_year: PatchField<i16>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub isbn: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub ddc_code: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub shelf_location: PatchField<String>,
    pub language: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub description: PatchField<String>,
}

#[derive(Debug, Clone)]
pub struct ListTitlesFilter {
    pub search: Option<String>,
    pub category_id: Option<Uuid>,
    pub available_only: bool,
    pub sort_by: TitleSortBy,
    pub sort_order: SortOrder,
}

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

pub async fn get_title(pool: &PgPool, id: Uuid) -> Result<BookTitle, AppError> {
    title_queries::find_by_id(pool, id).await
}

pub async fn create_title(
    pool: &PgPool,
    mut input: CreateTitleInput,
) -> Result<BookTitle, AppError> {
    if !category_repo::exists_active(pool, input.category_id).await? {
        return Err(AppError::bad_request_code(
            "INVALID_REFERENCE",
            "Kategori buku tidak ditemukan atau sudah dihapus",
        ));
    }
    input.title = require_non_empty(&input.title, "Judul buku")?;
    input.author = require_non_empty(&input.author, "Pengarang")?;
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
        return Err(AppError::bad_request_code(
            "INVALID_REFERENCE",
            "Kategori buku tidak ditemukan atau sudah dihapus",
        ));
    }
    if let Some(title) = input.title {
        input.title = Some(require_non_empty(&title, "Judul buku")?);
    }
    if let Some(author) = input.author {
        input.author = Some(require_non_empty(&author, "Pengarang")?);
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
