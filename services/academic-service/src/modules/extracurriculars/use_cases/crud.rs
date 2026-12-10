use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::extracurriculars::domain::{
    ExtracurricularDto, ExtracurricularRosterDto, SaveExtracurricularInput,
};
use crate::modules::extracurriculars::repo::{commands, queries};

pub(crate) async fn list(
    pool: &PgPool,
    semester_id: Uuid,
) -> Result<Vec<ExtracurricularDto>, AppError> {
    queries::list_with_counts_and_schedules(pool, semester_id).await
}

pub(crate) async fn rosters(
    pool: &PgPool,
    semester_id: Uuid,
) -> Result<Vec<ExtracurricularRosterDto>, AppError> {
    queries::list_rosters(pool, semester_id).await
}

pub(crate) async fn create(pool: &PgPool, input: SaveExtracurricularInput) -> Result<(), AppError> {
    let validated = input.validate()?;
    commands::create_tx(pool, &validated).await
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: SaveExtracurricularInput,
) -> Result<(), AppError> {
    let validated = input.validate()?;
    commands::update_tx(pool, id, &validated).await
}

pub(crate) async fn delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    commands::soft_delete(pool, id).await
}
