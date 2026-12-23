use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::reference_data::domain::{
    CreateReligionDto, ReligionResponseDto, UpdateReligionDto, validate_name,
};
use crate::modules::reference_data::repo::{commands, queries};

pub async fn get_by_id(pool: &PgPool, id: Uuid) -> Result<ReligionResponseDto, AppError> {
    queries::find_religion_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Agama tidak ditemukan"))
}

pub async fn create(
    pool: &PgPool,
    dto: &CreateReligionDto,
) -> Result<ReligionResponseDto, AppError> {
    let name = validate_name("Nama agama", &dto.name, 50)?;
    commands::create_religion(pool, &name, dto.is_active).await
}

pub async fn update(
    pool: &PgPool,
    id: Uuid,
    dto: &UpdateReligionDto,
) -> Result<ReligionResponseDto, AppError> {
    let name = match dto.name.as_deref() {
        Some(raw) => Some(validate_name("Nama agama", raw, 50)?),
        None => None,
    };
    commands::update_religion(pool, id, name.as_deref(), dto.is_active)
        .await?
        .ok_or_else(|| AppError::not_found("Agama tidak ditemukan"))
}

pub async fn delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    if !commands::soft_delete_religion(pool, id).await? {
        return Err(AppError::not_found("Agama tidak ditemukan"));
    }
    Ok(())
}
