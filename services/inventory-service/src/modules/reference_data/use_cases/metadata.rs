use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::reference_data::domain::InventoryMetadataDto;
use crate::modules::reference_data::repo;

pub(in crate::modules::reference_data) async fn get_metadata(
    pool: &PgPool,
) -> Result<InventoryMetadataDto, AppError> {
    let (categories, locations, conditions, statuses, funding_sources) = tokio::try_join!(
        repo::categories::list(pool, None),
        repo::locations::list(pool, None),
        repo::conditions::list(pool, None),
        repo::statuses::list(pool, None),
        repo::funding_sources::list(pool, None),
    )?;
    Ok(InventoryMetadataDto {
        categories,
        locations,
        conditions,
        statuses,
        funding_sources,
    })
}
