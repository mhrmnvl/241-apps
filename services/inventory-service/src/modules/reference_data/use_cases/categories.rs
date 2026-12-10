use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::Deserialize;
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::reference_data::domain::{
    InventoryCategoryDto, percent_to_bps, require_trimmed_len,
};
use crate::modules::reference_data::repo;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateCategoryInput {
    pub code: String,
    pub name: String,
    pub parent_id: Option<Uuid>,
    #[serde(default)]
    pub depreciation_rate_percent: f64,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCategoryInput {
    pub code: Option<String>,
    pub name: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub parent_id: PatchField<Uuid>,
    pub depreciation_rate_percent: Option<f64>,
}

pub(in crate::modules::reference_data) async fn list(
    pool: &PgPool,
    search: Option<&str>,
) -> Result<Vec<InventoryCategoryDto>, AppError> {
    repo::categories::list(pool, search).await
}

pub(in crate::modules::reference_data) async fn create(
    pool: &PgPool,
    input: CreateCategoryInput,
) -> Result<InventoryCategoryDto, AppError> {
    let code = require_trimmed_len("Kode kategori", &input.code, 50)?;
    let name = require_trimmed_len("Nama kategori", &input.name, 100)?;
    let bps = percent_to_bps(input.depreciation_rate_percent)?;
    if let Some(parent_id) = input.parent_id
        && !repo::categories::exists(pool, parent_id).await?
    {
        return Err(AppError::bad_request_code(
            "INVALID_REFERENCE",
            "Kategori induk tidak ditemukan",
        ));
    }
    repo::categories::insert(pool, &code, &name, input.parent_id, bps).await
}

pub(in crate::modules::reference_data) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: UpdateCategoryInput,
) -> Result<InventoryCategoryDto, AppError> {
    let code = input
        .code
        .as_deref()
        .map(|raw| require_trimmed_len("Kode kategori", raw, 50))
        .transpose()?;
    let name = input
        .name
        .as_deref()
        .map(|raw| require_trimmed_len("Nama kategori", raw, 100))
        .transpose()?;
    let bps = input
        .depreciation_rate_percent
        .map(percent_to_bps)
        .transpose()?;
    if let Some(&parent_id) = input.parent_id.value() {
        if parent_id == id {
            return Err(AppError::bad_request(
                "Kategori tidak boleh menjadi induk dirinya sendiri",
            ));
        }
        if !repo::categories::exists(pool, parent_id).await? {
            return Err(AppError::bad_request_code(
                "INVALID_REFERENCE",
                "Kategori induk tidak ditemukan",
            ));
        }
    }
    repo::categories::update(
        pool,
        id,
        code.as_deref(),
        name.as_deref(),
        &input.parent_id,
        bps,
    )
    .await
}

pub(in crate::modules::reference_data) async fn delete(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), AppError> {
    repo::categories::delete(pool, id).await
}
