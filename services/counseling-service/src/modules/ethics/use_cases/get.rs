use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::ethics::domain::EthicsRule;
use crate::modules::ethics::repo;

pub(crate) async fn execute(pool: &PgPool, id: Uuid) -> Result<EthicsRule, AppError> {
    repo::find_by_id(pool, id).await
}
