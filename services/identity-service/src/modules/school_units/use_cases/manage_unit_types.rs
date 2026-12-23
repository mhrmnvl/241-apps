use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::school_units::repo::type_repo;
use crate::modules::school_units::sub_domain::{
    CreateSchoolUnitTypeDto, SchoolUnitTypeDeletedResponseDto, SchoolUnitTypeItemResponseDto,
    UpdateSchoolUnitTypeDto,
};

pub async fn list(pool: &PgPool) -> Result<Vec<SchoolUnitTypeItemResponseDto>, AppError> {
    type_repo::list_unit_types(pool).await
}

pub async fn get_by_id(pool: &PgPool, id: Uuid) -> Result<SchoolUnitTypeItemResponseDto, AppError> {
    type_repo::find_unit_type_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Tipe sekolah tidak ditemukan"))
}

pub async fn create(
    pool: &PgPool,
    dto: &CreateSchoolUnitTypeDto,
) -> Result<SchoolUnitTypeItemResponseDto, AppError> {
    let code = dto.code.trim();
    let name = dto.name.trim();
    if code.is_empty() || code.len() > 20 || name.is_empty() || name.len() > 100 {
        return Err(AppError::bad_request(
            "Kode atau nama tipe sekolah tidak valid",
        ));
    }
    type_repo::create_unit_type(pool, code, name, dto.is_active).await
}

pub async fn update(
    pool: &PgPool,
    id: Uuid,
    dto: &UpdateSchoolUnitTypeDto,
) -> Result<SchoolUnitTypeItemResponseDto, AppError> {
    let name = dto.name.trim();
    if name.is_empty() || name.len() > 100 {
        return Err(AppError::bad_request("Nama tipe sekolah tidak valid"));
    }
    type_repo::update_unit_type(pool, id, name, dto.is_active)
        .await?
        .ok_or_else(|| AppError::not_found("Tipe sekolah tidak ditemukan"))
}

pub async fn remove(pool: &PgPool, id: Uuid) -> Result<SchoolUnitTypeDeletedResponseDto, AppError> {
    if !type_repo::delete_unit_type(pool, id).await? {
        return Err(AppError::not_found("Tipe sekolah tidak ditemukan"));
    }
    Ok(SchoolUnitTypeDeletedResponseDto { success: true })
}
