use service_kit::error::AppError;
use sqlx::PgPool;

use crate::modules::curricula::domain::{
    BulkUpdateCurriculumSubjectsRequest, BulkUpdateCurriculumSubjectsResultDto,
};
use crate::modules::curricula::repo::subjects_batch_repo;

pub(crate) async fn execute(
    pool: &PgPool,
    input: BulkUpdateCurriculumSubjectsRequest,
) -> Result<BulkUpdateCurriculumSubjectsResultDto, AppError> {
    input.validate()?;
    let updated = subjects_batch_repo::update_many(pool, &input.items).await?;
    Ok(BulkUpdateCurriculumSubjectsResultDto { updated })
}
