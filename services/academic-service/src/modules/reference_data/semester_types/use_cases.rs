use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use super::domain::{
    CreateSemesterTypeInput, PagedSemesterTypes, SemesterTypeDto, UpdateSemesterTypeInput,
};
use super::repo;

pub(super) async fn list_paged(
    pool: &PgPool,
    search: Option<&str>,
    is_active: Option<bool>,
    page: NormalizedPagination,
) -> Result<PagedSemesterTypes, AppError> {
    let (items, total) = repo::list_paged(pool, search, is_active, page).await?;
    Ok(PagedSemesterTypes { items, total })
}

pub(super) async fn get_by_id(pool: &PgPool, id: Uuid) -> Result<SemesterTypeDto, AppError> {
    repo::find_by_id(pool, id).await
}

pub(super) async fn create(
    pool: &PgPool,
    input: CreateSemesterTypeInput,
) -> Result<SemesterTypeDto, AppError> {
    let validated = input.validate()?;
    repo::insert(pool, &validated).await
}

pub(super) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: UpdateSemesterTypeInput,
) -> Result<SemesterTypeDto, AppError> {
    let validated = input.validate()?;
    repo::update(pool, id, &validated).await
}

pub(super) async fn delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    repo::find_by_id(pool, id).await?;
    if repo::has_active_semesters(pool, id).await? {
        return Err(AppError::bad_request(
            "Tipe semester masih digunakan oleh semester aktif",
        ));
    }
    repo::soft_delete(pool, id).await
}
