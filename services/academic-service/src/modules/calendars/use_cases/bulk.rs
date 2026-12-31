use service_kit::error::AppError;
use service_kit::ids::unique_batch;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::calendars::domain::validate_bulk_delete_ids;
use crate::modules::calendars::repo::bulk;

pub(crate) async fn delete(pool: &PgPool, ids: &[Uuid]) -> Result<(), AppError> {
    let unique_ids = validate_bulk_delete_ids(ids)?;
    bulk::soft_delete_tx(pool, &unique_ids).await
}

pub(crate) async fn set_public(
    pool: &PgPool,
    ids: &[Uuid],
    is_public: bool,
) -> Result<(), AppError> {
    if ids.is_empty() {
        return Err(AppError::bad_request("NO_CALENDAR_ENTRY_SELECTED"));
    }
    bulk::set_public_tx(pool, &unique_batch(ids)?, is_public).await
}
