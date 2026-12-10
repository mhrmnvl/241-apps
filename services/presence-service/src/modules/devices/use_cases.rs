use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use super::domain::{
    CreateDeviceInput, DeviceDto, DeviceWithTokenDto, ListDevicesFilter, UpdateDeviceInput,
    validate_device_name, validate_optional_location, validate_patch_location,
};
use super::repo;
use crate::shared::device_auth::issue_device_token;

pub(super) struct DevicePage {
    pub items: Vec<DeviceDto>,
    pub total: i64,
}

pub(super) async fn list(
    pool: &PgPool,
    filter: &ListDevicesFilter,
    page: NormalizedPagination,
) -> Result<DevicePage, AppError> {
    let (items, total) = repo::list_paged(pool, filter, page).await?;
    Ok(DevicePage { items, total })
}

pub(super) async fn register(
    pool: &PgPool,
    input: CreateDeviceInput,
) -> Result<DeviceWithTokenDto, AppError> {
    let name = validate_device_name(&input.name)?;
    let location = validate_optional_location(input.location)?;
    let (token, token_hash) = issue_device_token();
    let device = repo::insert(pool, &name, location.as_deref(), &token_hash).await?;
    Ok(DeviceWithTokenDto { device, token })
}

pub(super) async fn rotate_token(pool: &PgPool, id: Uuid) -> Result<DeviceWithTokenDto, AppError> {
    let (token, token_hash) = issue_device_token();
    let device = repo::rotate_token(pool, id, &token_hash).await?;
    Ok(DeviceWithTokenDto { device, token })
}

pub(super) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: UpdateDeviceInput,
) -> Result<DeviceDto, AppError> {
    let name = input
        .name
        .as_deref()
        .map(validate_device_name)
        .transpose()?;
    let location = validate_patch_location(input.location)?;
    repo::update(pool, id, name.as_deref(), location, input.is_active).await
}

pub(super) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<DeviceDto, AppError> {
    repo::soft_delete(pool, id).await
}
