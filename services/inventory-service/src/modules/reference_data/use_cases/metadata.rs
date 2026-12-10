use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::reference_data::domain::InventoryMetadataDto;
use crate::modules::reference_data::repo;

pub(in crate::modules::reference_data) async fn get_metadata(
    pool: &PgPool,
) -> Result<InventoryMetadataDto, AppError> {
    let mut conn = pool.acquire().await?;
    let categories = repo::categories::list(&mut *conn, None).await?;
    let locations = repo::locations::list(&mut *conn, None).await?;
    let conditions = repo::conditions::list(&mut *conn, None).await?;
    let statuses = repo::statuses::list(&mut *conn, None).await?;
    let funding_sources = repo::funding_sources::list(&mut *conn, None).await?;
    Ok(InventoryMetadataDto {
        categories,
        locations,
        conditions,
        statuses,
        funding_sources,
    })
}
