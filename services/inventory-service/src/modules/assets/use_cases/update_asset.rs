use chrono::NaiveDate;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::Deserialize;
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::assets::domain::{
    InventoryAssetDto, validate_non_negative_i32, validate_non_negative_i64,
};
use crate::modules::assets::repo;
use crate::modules::assets::repo::asset_commands::UpdateAssetParams;
use crate::modules::reference_data::domain::{patch_trimmed_len, require_trimmed_len};

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAssetInput {
    pub name: Option<String>,
    pub category_id: Option<Uuid>,
    pub asset_number: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub brand: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub model: PatchField<String>,
    pub purchase_date: Option<NaiveDate>,
    pub purchase_price: Option<i64>,
    pub useful_life_months: Option<i32>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub funding_source_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub image_url: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub notes: PatchField<String>,
}

fn validate_input(input: UpdateAssetInput) -> Result<UpdateAssetParams, AppError> {
    let name = input
        .name
        .as_deref()
        .map(|raw| require_trimmed_len("Nama aset", raw, 150))
        .transpose()?;
    let asset_number = input
        .asset_number
        .as_deref()
        .map(|raw| require_trimmed_len("Nomor aset", raw, 80))
        .transpose()?;
    let purchase_price = input
        .purchase_price
        .map(|val| validate_non_negative_i64("Harga pembelian", val))
        .transpose()?;
    let useful_life_months = input
        .useful_life_months
        .map(|val| validate_non_negative_i32("Masa manfaat", val))
        .transpose()?;
    Ok(UpdateAssetParams {
        name,
        category_id: input.category_id,
        asset_number,
        brand: patch_trimmed_len("Merek", input.brand, Some(100))?,
        model: patch_trimmed_len("Model", input.model, Some(100))?,
        purchase_date: input.purchase_date,
        purchase_price,
        useful_life_months,
        funding_source_id: input.funding_source_id,
        image_url: patch_trimmed_len("URL gambar", input.image_url, None)?,
        notes: patch_trimmed_len("Catatan", input.notes, None)?,
    })
}

pub(in crate::modules::assets) async fn execute(
    pool: &PgPool,
    id: Uuid,
    input: UpdateAssetInput,
) -> Result<InventoryAssetDto, AppError> {
    let params = validate_input(input)?;
    let mut tx = pool.begin().await?;
    if let Some(category_id) = params.category_id {
        repo::fetch_category_code(&mut tx, category_id).await?;
    }
    if let Some(&fs_id) = params.funding_source_id.value() {
        repo::ensure_funding_source_exists(&mut tx, fs_id).await?;
    }
    let updated = repo::asset_commands::update_asset(&mut tx, id, &params).await?;
    if !updated {
        return Err(AppError::not_found("Aset inventaris tidak ditemukan"));
    }
    let dto = repo::asset_queries::get_asset(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Aset inventaris tidak ditemukan"))?;
    tx.commit().await?;
    Ok(dto)
}
