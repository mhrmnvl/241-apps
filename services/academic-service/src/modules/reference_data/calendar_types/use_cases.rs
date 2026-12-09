use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use super::domain::{
    CalendarTypeDto, CreateCalendarTypeInput, PagedCalendarTypes, UpdateCalendarTypeInput,
};
use super::repo;

pub(super) async fn list_paged(
    pool: &PgPool,
    search: Option<&str>,
    is_active: Option<bool>,
    page: NormalizedPagination,
) -> Result<PagedCalendarTypes, AppError> {
    let (items, total) = repo::list_paged(pool, search, is_active, page).await?;
    Ok(PagedCalendarTypes { items, total })
}

pub(super) async fn get_by_id(pool: &PgPool, id: Uuid) -> Result<CalendarTypeDto, AppError> {
    repo::find_by_id(pool, id).await
}

pub(super) async fn create(
    pool: &PgPool,
    input: CreateCalendarTypeInput,
) -> Result<CalendarTypeDto, AppError> {
    let validated = input.validate()?;
    repo::insert(pool, &validated).await
}

pub(super) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: UpdateCalendarTypeInput,
) -> Result<CalendarTypeDto, AppError> {
    let validated = input.validate()?;
    repo::update(pool, id, &validated).await
}

pub(super) async fn delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    repo::soft_delete(pool, id).await
}
