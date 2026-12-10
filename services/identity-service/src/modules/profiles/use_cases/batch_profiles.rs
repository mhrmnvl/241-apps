use std::collections::HashSet;

use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::profiles::domain::ProfileSummaryResponseDto;
use crate::modules::profiles::repo::batch_repo;

const MAX_BATCH: usize = 200;

pub async fn execute(
    pool: &PgPool,
    user_ids: &[Uuid],
) -> Result<Vec<ProfileSummaryResponseDto>, AppError> {
    if user_ids.is_empty() || user_ids.len() > MAX_BATCH {
        return Err(AppError::bad_request(
            "Jumlah userIds harus antara 1 sampai 200",
        ));
    }
    let unique: Vec<Uuid> = user_ids
        .iter()
        .copied()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    batch_repo::find_summaries_by_user_ids(pool, &unique).await
}
