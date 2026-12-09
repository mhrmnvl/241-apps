use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::reference_data::domain::{BloodTypeResponseDto, ReferenceListQuery};
use crate::modules::reference_data::repo;

pub async fn execute(
    pool: &PgPool,
    query: &ReferenceListQuery,
) -> Result<(Vec<BloodTypeResponseDto>, i64), AppError> {
    repo::list_blood_types(pool, query).await
}
