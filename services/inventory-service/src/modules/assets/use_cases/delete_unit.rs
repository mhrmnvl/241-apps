use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::assets::domain::is_locked_unit_status_key;
use crate::modules::assets::repo;

pub(in crate::modules::assets) async fn execute(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let current = repo::unit_commands::lock_unit_for_mutation(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Unit aset tidak ditemukan"))?;
    if is_locked_unit_status_key(current.status_key) {
        return Err(AppError::conflict(
            "RESOURCE_IN_USE",
            "Unit sedang dipinjam atau menunggu persetujuan",
        ));
    }
    repo::unit_commands::soft_delete_unit(&mut tx, id).await?;
    tx.commit().await?;
    Ok(())
}
