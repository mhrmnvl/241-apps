use platform_core::error::AppError;
use platform_core::ids::dedup_uuids;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::profiles::domain::{ProfileNameResponseDto, ProfileSummaryResponseDto};
use crate::modules::profiles::repo::{batch_repo, names_repo};

const MAX_BATCH: usize = 200;

pub async fn execute(
    pool: &PgPool,
    user_ids: &[Uuid],
) -> Result<Vec<ProfileSummaryResponseDto>, AppError> {
    batch_repo::find_summaries_by_user_ids(pool, &bounded(user_ids)?).await
}

pub async fn names(
    pool: &PgPool,
    user_ids: &[Uuid],
) -> Result<Vec<ProfileNameResponseDto>, AppError> {
    names_repo::find_names_by_user_ids(pool, &bounded(user_ids)?).await
}

fn bounded(user_ids: &[Uuid]) -> Result<Vec<Uuid>, AppError> {
    if user_ids.is_empty() || user_ids.len() > MAX_BATCH {
        return Err(AppError::bad_request(
            "Jumlah userIds harus antara 1 sampai 200",
        ));
    }
    Ok(dedup_uuids(user_ids.iter().copied()))
}
