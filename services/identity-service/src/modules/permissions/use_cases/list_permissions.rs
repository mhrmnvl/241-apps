use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::permissions::domain::PermissionCatalogItemResponseDto;
use crate::modules::permissions::repo;

pub async fn execute(pool: &PgPool) -> Result<Vec<PermissionCatalogItemResponseDto>, AppError> {
    repo::list_all(pool).await
}
