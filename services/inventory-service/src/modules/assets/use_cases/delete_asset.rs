use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::assets::domain::is_locked_unit_status_key;
use crate::modules::assets::repo;

pub(in crate::modules::assets) async fn execute(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    if !repo::asset_commands::lock_active_asset_exists(&mut tx, id).await? {
        return Err(AppError::not_found("Aset inventaris tidak ditemukan"));
    }
    let status_keys = repo::unit_commands::lock_units_status_for_asset(&mut tx, id).await?;
    if status_keys.into_iter().any(is_locked_unit_status_key) {
        return Err(AppError::conflict(
            "RESOURCE_IN_USE",
            "Aset memiliki unit yang sedang dipinjam atau menunggu persetujuan",
        ));
    }
    repo::asset_commands::soft_delete_asset_and_units(&mut tx, id).await?;
    tx.commit().await?;
    Ok(())
}
