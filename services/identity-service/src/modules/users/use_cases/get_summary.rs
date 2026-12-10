use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::users::domain::UserStatsResponseDto;
use crate::modules::users::repo;

pub async fn execute(pool: &PgPool) -> Result<UserStatsResponseDto, AppError> {
    repo::get_stats(pool).await
}
