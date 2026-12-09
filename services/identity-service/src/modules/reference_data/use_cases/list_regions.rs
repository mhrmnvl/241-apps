use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::reference_data::domain::RegionNodeResponseDto;
use crate::modules::reference_data::repo;

pub async fn provinces(pool: &PgPool) -> Result<Vec<RegionNodeResponseDto>, AppError> {
    repo::list_provinces(pool).await
}

pub async fn children(
    pool: &PgPool,
    parent_code: &str,
) -> Result<Vec<RegionNodeResponseDto>, AppError> {
    repo::list_region_children(pool, parent_code).await
}
