use platform_core::error::AppError;
use sqlx::PgPool;

use crate::catalog;
use crate::modules::permissions::domain::PermissionSyncResponseDto;

pub async fn execute(pool: &PgPool) -> Result<PermissionSyncResponseDto, AppError> {
    catalog::sync::sync_catalog(pool).await?;
    Ok(PermissionSyncResponseDto {
        message: "Permission catalog synced successfully".to_owned(),
    })
}
