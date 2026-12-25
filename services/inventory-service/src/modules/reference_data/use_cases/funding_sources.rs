use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::Deserialize;
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::reference_data::domain::{
    InventoryFundingSourceDto, optional_trimmed_len, patch_trimmed_len, require_trimmed_len,
};
use crate::modules::reference_data::repo;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateFundingSourceInput {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateFundingSourceInput {
    pub code: Option<String>,
    pub name: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub description: PatchField<String>,
}

pub(in crate::modules::reference_data) async fn list(
    pool: &PgPool,
    search: Option<&str>,
) -> Result<Vec<InventoryFundingSourceDto>, AppError> {
    repo::funding_sources::list(pool, search).await
}

pub(in crate::modules::reference_data) async fn create(
    pool: &PgPool,
    input: CreateFundingSourceInput,
) -> Result<InventoryFundingSourceDto, AppError> {
    let code = require_trimmed_len("fundingSourceCode", &input.code, 50)?;
    let name = require_trimmed_len("fundingSourceName", &input.name, 100)?;
    let description = optional_trimmed_len("description", input.description, None)?;
    repo::funding_sources::insert(pool, &code, &name, description.as_deref()).await
}

pub(in crate::modules::reference_data) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: UpdateFundingSourceInput,
) -> Result<InventoryFundingSourceDto, AppError> {
    let code = input
        .code
        .as_deref()
        .map(|raw| require_trimmed_len("fundingSourceCode", raw, 50))
        .transpose()?;
    let name = input
        .name
        .as_deref()
        .map(|raw| require_trimmed_len("fundingSourceName", raw, 100))
        .transpose()?;
    let description = patch_trimmed_len("description", input.description, None)?;
    repo::funding_sources::update(pool, id, code.as_deref(), name.as_deref(), &description).await
}

pub(in crate::modules::reference_data) async fn delete(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), AppError> {
    repo::funding_sources::delete(pool, id).await
}
