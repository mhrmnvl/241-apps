use std::collections::HashMap;

use service_kit::error::AppError;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::modules::assets::domain::InventoryAssetCountDto;

pub(in crate::modules::assets) async fn fetch_unit_counts(
    conn: &mut PgConnection,
    asset_ids: &[Uuid],
) -> Result<HashMap<Uuid, InventoryAssetCountDto>, AppError> {
    let rows: Vec<(Uuid, i64, i64)> = sqlx::query_as(
        "SELECT u.asset_id, COUNT(*), COUNT(*) FILTER (WHERE s.allow_transactions AND c.is_usable)
         FROM inventory_asset_units u
         JOIN inventory_statuses s ON s.id = u.status_id
         JOIN inventory_conditions c ON c.id = u.condition_id
         WHERE u.asset_id = ANY($1) AND u.deleted_at IS NULL
         GROUP BY u.asset_id",
    )
    .bind(asset_ids)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(asset_id, units, available)| (asset_id, InventoryAssetCountDto { units, available }))
        .collect())
}
