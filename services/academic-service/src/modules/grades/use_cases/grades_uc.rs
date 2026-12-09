use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::grades::domain::{
    CreateGradeInput, GradeDto, GradeSummaryDto, PagedGrades, UpdateGradeInput, validate_ids_batch,
};
use crate::modules::grades::repo::grades_repo;

pub(crate) async fn list_paged(
    pool: &PgPool,
    search: Option<&str>,
    is_active: Option<bool>,
    page: NormalizedPagination,
) -> Result<PagedGrades, AppError> {
    let (items, total) = grades_repo::list_paged(pool, search, is_active, page).await?;
    Ok(PagedGrades { items, total })
}

pub(crate) async fn get_by_id(pool: &PgPool, id: Uuid) -> Result<GradeDto, AppError> {
    grades_repo::find_by_id(pool, id).await
}

pub(crate) async fn create(pool: &PgPool, input: CreateGradeInput) -> Result<GradeDto, AppError> {
    let validated = input.validate()?;
    grades_repo::insert(pool, &validated).await
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: UpdateGradeInput,
) -> Result<GradeDto, AppError> {
    let validated = input.validate()?;
    grades_repo::update(pool, id, &validated).await
}

pub(crate) async fn delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    grades_repo::soft_delete(pool, id).await
}

pub(crate) async fn list_active(pool: &PgPool) -> Result<Vec<GradeSummaryDto>, AppError> {
    grades_repo::list_active_summaries(pool).await
}

pub(crate) async fn list_levels(pool: &PgPool) -> Result<Vec<i32>, AppError> {
    grades_repo::list_active_levels(pool).await
}

pub(crate) async fn list_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<GradeSummaryDto>, AppError> {
    let unique = validate_ids_batch(ids)?;
    if unique.is_empty() {
        return Ok(Vec::new());
    }
    grades_repo::list_summaries_by_ids(pool, &unique).await
}

pub(crate) async fn get_by_level(
    pool: &PgPool,
    level: i32,
) -> Result<Option<GradeSummaryDto>, AppError> {
    grades_repo::find_summary_by_level(pool, level).await
}
