use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::reference_data::domain::{
    BloodTypeResponseDto, CreateBloodTypeDto, UpdateBloodTypeDto, validate_name,
};
use crate::modules::reference_data::repo::{commands, queries};

pub async fn get_by_id(pool: &PgPool, id: Uuid) -> Result<BloodTypeResponseDto, AppError> {
    queries::find_blood_type_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Golongan darah tidak ditemukan"))
}

pub async fn create(
    pool: &PgPool,
    dto: &CreateBloodTypeDto,
) -> Result<BloodTypeResponseDto, AppError> {
    let name = validate_name("Golongan darah", &dto.name, 10)?;
    commands::create_blood_type(pool, &name, dto.is_active).await
}

pub async fn update(
    pool: &PgPool,
    id: Uuid,
    dto: &UpdateBloodTypeDto,
) -> Result<BloodTypeResponseDto, AppError> {
    let name = match dto.name.as_deref() {
        Some(raw) => Some(validate_name("Golongan darah", raw, 10)?),
        None => None,
    };
    commands::update_blood_type(pool, id, name.as_deref(), dto.is_active)
        .await?
        .ok_or_else(|| AppError::not_found("Golongan darah tidak ditemukan"))
}

pub async fn delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    if !commands::soft_delete_blood_type(pool, id).await? {
        return Err(AppError::not_found("Golongan darah tidak ditemukan"));
    }
    Ok(())
}
