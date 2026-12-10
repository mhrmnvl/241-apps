use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use crate::modules::reference_data::domain::InventoryStatusKey;

#[derive(FromRow)]
pub(in crate::modules::assets) struct LockedAssetSeqRow {
    pub asset_number: String,
    pub purchase_price: i64,
    pub next_unit_seq: i32,
}

pub(in crate::modules::assets) struct LockedUnitRow {
    pub status_id: Uuid,
    pub status_key: Option<InventoryStatusKey>,
}

pub(in crate::modules::assets) struct UpdateUnitParams {
    pub condition_id: Option<Uuid>,
    pub status_id: Option<Uuid>,
    pub location_id: Option<Uuid>,
    pub custodian_id: PatchField<Uuid>,
    pub barcode: PatchField<String>,
    pub notes: PatchField<String>,
}

pub(in crate::modules::assets) struct InsertUnitsBatchParams<'a> {
    pub asset_id: Uuid,
    pub purchase_price: i64,
    pub condition_id: Uuid,
    pub status_id: Uuid,
    pub location_id: Uuid,
    pub unit_numbers: &'a [String],
    pub barcodes: &'a [String],
}

pub(in crate::modules::assets) async fn insert_units_batch(
    conn: &mut PgConnection,
    params: &InsertUnitsBatchParams<'_>,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO inventory_asset_units (
             asset_id, unit_number, barcode, current_book_value,
             condition_id, status_id, location_id
         )
         SELECT $1, u.unit_number, u.barcode, $2, $3, $4, $5
         FROM UNNEST($6::text[], $7::text[]) AS u(unit_number, barcode)",
    )
    .bind(params.asset_id)
    .bind(params.purchase_price)
    .bind(params.condition_id)
    .bind(params.status_id)
    .bind(params.location_id)
    .bind(params.unit_numbers)
    .bind(params.barcodes)
    .execute(conn)
    .await?;
    Ok(())
}

pub(in crate::modules::assets) async fn lock_asset_for_add_units(
    conn: &mut PgConnection,
    asset_id: Uuid,
) -> Result<Option<LockedAssetSeqRow>, AppError> {
    let row: Option<LockedAssetSeqRow> = sqlx::query_as(
        "SELECT asset_number, purchase_price, next_unit_seq
         FROM inventory_assets
         WHERE id = $1 AND deleted_at IS NULL
         FOR UPDATE",
    )
    .bind(asset_id)
    .fetch_optional(conn)
    .await?;
    Ok(row)
}

pub(in crate::modules::assets) async fn bump_asset_unit_seq(
    conn: &mut PgConnection,
    asset_id: Uuid,
    next_unit_seq: i32,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE inventory_assets
         SET next_unit_seq = $2, version = version + 1, updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(asset_id)
    .bind(next_unit_seq)
    .execute(conn)
    .await?;
    Ok(())
}

pub(in crate::modules::assets) async fn lock_units_status_for_asset(
    conn: &mut PgConnection,
    asset_id: Uuid,
) -> Result<Vec<Option<InventoryStatusKey>>, AppError> {
    let raw_keys: Vec<Option<String>> = sqlx::query_scalar(
        "SELECT s.system_key
         FROM inventory_asset_units u
         JOIN inventory_statuses s ON s.id = u.status_id
         WHERE u.asset_id = $1 AND u.deleted_at IS NULL
         ORDER BY u.id ASC
         FOR UPDATE OF u",
    )
    .bind(asset_id)
    .fetch_all(conn)
    .await?;
    raw_keys
        .into_iter()
        .map(|k| k.as_deref().map(InventoryStatusKey::from_db).transpose())
        .collect()
}

pub(in crate::modules::assets) async fn lock_unit_for_mutation(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<LockedUnitRow>, AppError> {
    let row: Option<(Uuid, Option<String>)> = sqlx::query_as(
        "SELECT u.status_id, s.system_key
         FROM inventory_asset_units u
         JOIN inventory_assets a ON a.id = u.asset_id
         JOIN inventory_statuses s ON s.id = u.status_id
         WHERE u.id = $1 AND u.deleted_at IS NULL AND a.deleted_at IS NULL
         FOR UPDATE OF u",
    )
    .bind(id)
    .fetch_optional(conn)
    .await?;
    row.map(|(status_id, raw_key)| {
        let status_key = raw_key
            .as_deref()
            .map(InventoryStatusKey::from_db)
            .transpose()?;
        Ok(LockedUnitRow {
            status_id,
            status_key,
        })
    })
    .transpose()
}

pub(in crate::modules::assets) async fn update_unit(
    conn: &mut PgConnection,
    id: Uuid,
    params: &UpdateUnitParams,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE inventory_asset_units
         SET condition_id = COALESCE($2, condition_id),
             status_id = COALESCE($3, status_id),
             location_id = COALESCE($4, location_id),
             custodian_id = CASE WHEN $5 THEN $6 ELSE custodian_id END,
             barcode = CASE WHEN $7 THEN $8 ELSE barcode END,
             notes = CASE WHEN $9 THEN $10 ELSE notes END,
             version = version + 1,
             updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(params.condition_id)
    .bind(params.status_id)
    .bind(params.location_id)
    .bind(params.custodian_id.is_changed())
    .bind(params.custodian_id.value().copied())
    .bind(params.barcode.is_changed())
    .bind(params.barcode.value().map(String::as_str))
    .bind(params.notes.is_changed())
    .bind(params.notes.value().map(String::as_str))
    .execute(conn)
    .await?;
    Ok(())
}

pub(in crate::modules::assets) async fn soft_delete_unit(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE inventory_asset_units
         SET deleted_at = now(), version = version + 1, updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(conn)
    .await?;
    Ok(())
}
