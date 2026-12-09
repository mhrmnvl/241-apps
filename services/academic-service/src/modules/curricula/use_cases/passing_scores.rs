use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::curricula::domain::{
    PassingScoreQuery, ResolvedPassingScoreDto, validate_passing_score_queries,
};
use crate::modules::curricula::repo::subjects_batch_repo;

pub(crate) async fn resolve_passing_scores(
    pool: &PgPool,
    queries: &[PassingScoreQuery],
) -> Result<Vec<ResolvedPassingScoreDto>, AppError> {
    let unique = validate_passing_score_queries(queries)?;
    if unique.is_empty() {
        return Ok(Vec::new());
    }
    subjects_batch_repo::find_passing_scores(pool, &unique).await
}
