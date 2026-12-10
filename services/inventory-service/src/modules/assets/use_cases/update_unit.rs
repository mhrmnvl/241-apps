use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::Deserialize;
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::assets::domain::{InventoryAssetUnitDto, is_locked_unit_status_key};
use crate::modules::assets::repo;
use crate::modules::assets::repo::unit_commands::UpdateUnitParams;
use crate::modules::reference_data::domain::patch_trimmed_len;

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUnitInput {
    pub condition_id: Option<Uuid>,
    pub status_id: Option<Uuid>,
    pub location_id: Option<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub custodian_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub barcode: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub notes: PatchField<String>,
}

pub(in crate::modules::assets) async fn execute(
    pool: &PgPool,
    id: Uuid,
    input: UpdateUnitInput,
) -> Result<InventoryAssetUnitDto, AppError> {
    let params = UpdateUnitParams {
        condition_id: input.condition_id,
        status_id: input.status_id,
        location_id: input.location_id,
        custodian_id: input.custodian_id,
        barcode: patch_trimmed_len("Barcode", input.barcode, Some(100))?,
        notes: patch_trimmed_len("Catatan", input.notes, None)?,
    };

    let mut tx = pool.begin().await?;
    let current = repo::unit_commands::lock_unit_for_mutation(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Unit aset tidak ditemukan"))?;

    if let Some(new_status_id) = params.status_id
        && new_status_id != current.status_id
    {
        if is_locked_unit_status_key(current.status_key) {
            return Err(AppError::conflict(
                "UNIT_STATUS_LOCKED",
                "Status unit yang sedang dipinjam atau menunggu persetujuan tidak dapat diubah",
            ));
        }
        repo::ensure_assignable_unit_status(&mut tx, new_status_id).await?;
    }
    if let Some(condition_id) = params.condition_id {
        repo::ensure_condition_exists(&mut tx, condition_id).await?;
    }
    if let Some(location_id) = params.location_id {
        repo::ensure_location_exists(&mut tx, location_id).await?;
    }

    repo::unit_commands::update_unit(&mut tx, id, &params).await?;
    let dto = repo::unit_queries::get_unit(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Unit aset tidak ditemukan"))?;
    tx.commit().await?;
    Ok(dto)
}
