use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::Deserialize;
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::reference_data::domain::{
    InventoryLocationDto, optional_trimmed_len, patch_trimmed_len, require_trimmed_len,
};
use crate::modules::reference_data::repo;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateLocationInput {
    pub code: String,
    pub name: String,
    pub building: Option<String>,
    pub room: Option<String>,
    pub rack: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateLocationInput {
    pub code: Option<String>,
    pub name: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub building: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub room: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub rack: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub description: PatchField<String>,
}

pub(in crate::modules::reference_data) async fn list(
    pool: &PgPool,
    search: Option<&str>,
) -> Result<Vec<InventoryLocationDto>, AppError> {
    repo::locations::list(pool, search).await
}

pub(in crate::modules::reference_data) async fn create(
    pool: &PgPool,
    mut input: CreateLocationInput,
) -> Result<InventoryLocationDto, AppError> {
    input.code = require_trimmed_len("locationCode", &input.code, 50)?;
    input.name = require_trimmed_len("locationName", &input.name, 100)?;
    input.building = optional_trimmed_len("building", input.building, Some(100))?;
    input.room = optional_trimmed_len("room", input.room, Some(100))?;
    input.rack = optional_trimmed_len("shelf", input.rack, Some(50))?;
    input.description = optional_trimmed_len("description", input.description, None)?;
    repo::locations::insert(pool, &input).await
}

pub(in crate::modules::reference_data) async fn update(
    pool: &PgPool,
    id: Uuid,
    mut input: UpdateLocationInput,
) -> Result<InventoryLocationDto, AppError> {
    input.code = input
        .code
        .as_deref()
        .map(|raw| require_trimmed_len("locationCode", raw, 50))
        .transpose()?;
    input.name = input
        .name
        .as_deref()
        .map(|raw| require_trimmed_len("locationName", raw, 100))
        .transpose()?;
    input.building = patch_trimmed_len("building", input.building, Some(100))?;
    input.room = patch_trimmed_len("room", input.room, Some(100))?;
    input.rack = patch_trimmed_len("shelf", input.rack, Some(50))?;
    input.description = patch_trimmed_len("description", input.description, None)?;
    repo::locations::update(pool, id, &input).await
}

pub(in crate::modules::reference_data) async fn delete(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), AppError> {
    repo::locations::delete(pool, id).await
}
