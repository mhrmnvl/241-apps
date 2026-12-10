use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::assets::domain::InventoryAssetDto;
use crate::modules::assets::repo;

pub(in crate::modules::assets) async fn execute(
    pool: &PgPool,
    id: Uuid,
) -> Result<InventoryAssetDto, AppError> {
    let mut conn = pool.acquire().await?;
    repo::asset_queries::get_asset(&mut conn, id)
        .await?
        .ok_or_else(|| AppError::not_found("Aset inventaris tidak ditemukan"))
}
