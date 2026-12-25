use platform_core::error::AppError;
use platform_core::ids::unique_batch;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::academic_years::domain::{
    AcademicYearDto, AcademicYearSummaryDto, CreateAcademicYearInput, PagedAcademicYears,
    UpdateAcademicYearInput,
};
use crate::modules::academic_years::repo::{commands, queries};

pub(crate) async fn list_paged(
    pool: &PgPool,
    search: Option<&str>,
    page: NormalizedPagination,
) -> Result<PagedAcademicYears, AppError> {
    let (items, total) = queries::list_paged(pool, search, page).await?;
    Ok(PagedAcademicYears { items, total })
}

pub(crate) async fn get_by_id(pool: &PgPool, id: Uuid) -> Result<AcademicYearDto, AppError> {
    queries::find_by_id(pool, id).await
}

pub(crate) async fn create(
    pool: &PgPool,
    input: CreateAcademicYearInput,
) -> Result<AcademicYearDto, AppError> {
    let validated = input.validate()?;
    if validated.is_active.unwrap_or(false) {
        commands::insert_active_tx(pool, &validated.name, validated.start_year).await
    } else {
        commands::insert_inactive(pool, &validated.name, validated.start_year).await
    }
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: UpdateAcademicYearInput,
) -> Result<AcademicYearDto, AppError> {
    let validated = input.validate()?;
    commands::update(pool, id, &validated).await
}

pub(crate) async fn get_active_summary(
    pool: &PgPool,
) -> Result<Option<AcademicYearSummaryDto>, AppError> {
    queries::find_active_summary(pool).await
}

pub(crate) async fn list_all_summaries(
    pool: &PgPool,
) -> Result<Vec<AcademicYearSummaryDto>, AppError> {
    queries::list_all_summaries(pool).await
}

pub(crate) async fn list_summaries_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<AcademicYearSummaryDto>, AppError> {
    let unique = unique_batch(ids)?;
    if unique.is_empty() {
        return Ok(Vec::new());
    }
    queries::list_summaries_by_ids(pool, &unique).await
}

pub(crate) async fn get_summary_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<AcademicYearSummaryDto>, AppError> {
    queries::find_summary_by_id(pool, id).await
}
