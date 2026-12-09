use platform_core::error::AppError;
use serde::Deserialize;
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::catalog::domain::{BookCategory, require_non_empty};
use crate::modules::catalog::repo::category_repo;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateCategoryInput {
    pub code: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCategoryInput {
    pub code: Option<String>,
    pub name: Option<String>,
}

pub async fn list_categories(pool: &PgPool) -> Result<Vec<BookCategory>, AppError> {
    category_repo::list_all(pool).await
}

pub async fn create_category(
    pool: &PgPool,
    input: CreateCategoryInput,
) -> Result<BookCategory, AppError> {
    let code = require_non_empty(&input.code, "Kode kategori")?;
    let name = require_non_empty(&input.name, "Nama kategori")?;
    category_repo::insert(pool, &code, &name).await
}

pub async fn update_category(
    pool: &PgPool,
    id: Uuid,
    input: UpdateCategoryInput,
) -> Result<BookCategory, AppError> {
    let code = input
        .code
        .as_deref()
        .map(|value| require_non_empty(value, "Kode kategori"))
        .transpose()?;
    let name = input
        .name
        .as_deref()
        .map(|value| require_non_empty(value, "Nama kategori"))
        .transpose()?;
    category_repo::update(pool, id, code.as_deref(), name.as_deref()).await
}

pub async fn delete_category(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    category_repo::soft_delete(pool, id).await
}
