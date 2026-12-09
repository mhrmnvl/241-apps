use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::domain::{ReplaceSubjectLayoutInput, SubjectLayoutEntryDto};
use super::repo;

pub(crate) async fn list_by_grade(
    pool: &PgPool,
    grade_id: Uuid,
) -> Result<Vec<SubjectLayoutEntryDto>, AppError> {
    repo::list_by_grade(pool, grade_id).await
}

pub(crate) async fn replace_for_grade(
    pool: &PgPool,
    grade_id: Uuid,
    input: ReplaceSubjectLayoutInput,
) -> Result<Vec<SubjectLayoutEntryDto>, AppError> {
    let entries = input.validate()?;
    repo::replace_for_grade_tx(pool, grade_id, &entries).await
}
