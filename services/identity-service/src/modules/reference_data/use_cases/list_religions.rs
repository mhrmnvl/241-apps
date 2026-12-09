use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::reference_data::domain::{ReferenceListQuery, ReligionResponseDto};
use crate::modules::reference_data::repo;

pub async fn execute(
    pool: &PgPool,
    query: &ReferenceListQuery,
) -> Result<(Vec<ReligionResponseDto>, i64), AppError> {
    repo::list_religions(pool, query).await
}
