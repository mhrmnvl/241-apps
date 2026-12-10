use platform_core::error::AppError;
use serde::Deserialize;
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::assets::domain::{
    InventoryAssetUnitDto, format_unit_number, validate_quantity,
};
use crate::modules::assets::repo;
use crate::modules::assets::repo::unit_commands::InsertUnitsBatchParams;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AddUnitsInput {
    pub quantity: Option<i32>,
    pub condition_id: Uuid,
    pub status_id: Uuid,
    pub location_id: Uuid,
}

pub(in crate::modules::assets) async fn execute(
    pool: &PgPool,
    asset_id: Uuid,
    input: AddUnitsInput,
) -> Result<Vec<InventoryAssetUnitDto>, AppError> {
    let quantity = validate_quantity(input.quantity)?;
    let mut tx = pool.begin().await?;

    let asset = repo::unit_commands::lock_asset_for_add_units(&mut tx, asset_id)
        .await?
        .ok_or_else(|| AppError::not_found("Aset inventaris tidak ditemukan"))?;
    repo::ensure_condition_exists(&mut tx, input.condition_id).await?;
    repo::ensure_assignable_unit_status(&mut tx, input.status_id).await?;
    repo::ensure_location_exists(&mut tx, input.location_id).await?;

    let start_seq = asset.next_unit_seq + 1;
    let end_seq = asset.next_unit_seq + quantity;
    repo::unit_commands::bump_asset_unit_seq(&mut tx, asset_id, end_seq).await?;

    let unit_numbers: Vec<String> = (start_seq..=end_seq)
        .map(|seq| format_unit_number(&asset.asset_number, seq))
        .collect();
    repo::unit_commands::insert_units_batch(
        &mut tx,
        &InsertUnitsBatchParams {
            asset_id,
            purchase_price: asset.purchase_price,
            condition_id: input.condition_id,
            status_id: input.status_id,
            location_id: input.location_id,
            unit_numbers: &unit_numbers,
            barcodes: &unit_numbers,
        },
    )
    .await?;

    let units = repo::unit_queries::list_units_for_asset(&mut tx, asset_id).await?;
    tx.commit().await?;
    Ok(units)
}
