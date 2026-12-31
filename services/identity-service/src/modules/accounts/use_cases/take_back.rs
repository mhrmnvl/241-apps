use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::accounts::repo::take_back;

pub async fn execute(pool: &PgPool, user_id: Uuid) -> Result<(), AppError> {
    take_back::take_back_account(pool, user_id).await
}
