use service_kit::error::AppError;
use service_kit::ids::unique_batch;
use sqlx::PgPool;
use uuid::Uuid;

use super::domain::{AchievementDto, SaveAchievementInput, validate_enrollment_ids};
use super::repo;

pub(crate) async fn list(
    pool: &PgPool,
    semester_id: Uuid,
) -> Result<Vec<AchievementDto>, AppError> {
    repo::list_by_semester(pool, semester_id).await
}

pub(crate) async fn by_enrollments(
    pool: &PgPool,
    semester_id: Uuid,
    enrollment_ids: &[Uuid],
) -> Result<Vec<AchievementDto>, AppError> {
    let unique = validate_enrollment_ids(enrollment_ids)?;
    if unique.is_empty() {
        return Ok(Vec::new());
    }
    repo::list_by_enrollments(pool, semester_id, &unique).await
}

pub(crate) async fn create(pool: &PgPool, input: SaveAchievementInput) -> Result<(), AppError> {
    let validated = input.validate()?;
    repo::create_tx(pool, &validated).await
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: SaveAchievementInput,
) -> Result<(), AppError> {
    let validated = input.validate()?;
    repo::update_tx(pool, id, &validated).await
}

pub(crate) async fn set_public(
    pool: &PgPool,
    ids: &[Uuid],
    is_public: bool,
) -> Result<(), AppError> {
    if ids.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "ids"));
    }
    let ids = unique_batch(ids)?;
    repo::bulk::set_public(pool, &ids, is_public).await
}

pub(crate) async fn delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    repo::soft_delete(pool, id).await
}
