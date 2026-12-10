use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::calendars::domain::validate_bulk_delete_ids;
use crate::modules::calendars::repo::commands;

pub(crate) async fn bulk_delete(pool: &PgPool, ids: &[Uuid]) -> Result<(), AppError> {
    let unique_ids = validate_bulk_delete_ids(ids)?;
    commands::bulk_soft_delete_tx(pool, &unique_ids).await
}
