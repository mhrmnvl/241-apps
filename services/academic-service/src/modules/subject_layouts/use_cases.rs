use std::collections::HashSet;

use service_kit::error::AppError;
use service_kit::ids::unique_batch;
use sqlx::PgPool;
use uuid::Uuid;

use super::domain::SubjectLayoutEntryDto;
use super::repo;
use crate::shared::subject_order::list_subject_places;

pub(crate) async fn list_by_grade(
    pool: &PgPool,
    grade_id: Uuid,
) -> Result<Vec<SubjectLayoutEntryDto>, AppError> {
    let (places, subject_ids) = tokio::try_join!(
        list_subject_places(pool),
        repo::load_curriculum_subject_ids(pool, grade_id),
    )?;
    Ok(places
        .into_iter()
        .filter(|place| !place.is_deleted && subject_ids.contains(&place.subject_id))
        .map(SubjectLayoutEntryDto::from)
        .collect())
}

pub(crate) async fn list_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<SubjectLayoutEntryDto>, AppError> {
    let wanted: HashSet<Uuid> = unique_batch(ids)?.into_iter().collect();
    if wanted.is_empty() {
        return Ok(Vec::new());
    }
    Ok(list_subject_places(pool)
        .await?
        .into_iter()
        .filter(|place| wanted.contains(&place.subject_id))
        .map(SubjectLayoutEntryDto::from)
        .collect())
}
