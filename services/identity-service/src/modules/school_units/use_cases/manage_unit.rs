use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::school_units::domain::{
    CreateSchoolUnitDto, SchoolUnitDetailResponseDto, UpdateSchoolUnitDto, validate_school_status,
};
use crate::modules::school_units::repo::unit_repo;

pub async fn get(pool: &PgPool) -> Result<SchoolUnitDetailResponseDto, AppError> {
    unit_repo::fetch_first_school_unit_detail(pool)
        .await?
        .ok_or_else(|| {
            AppError::not_found_code(
                "SCHOOL_UNIT_NOT_SET_UP",
                "Profil sekolah belum diisi. Admin dapat melengkapinya di menu Profil Sekolah.",
            )
        })
}

pub async fn create(
    pool: &PgPool,
    dto: &CreateSchoolUnitDto,
) -> Result<SchoolUnitDetailResponseDto, AppError> {
    if unit_repo::find_active_unit_id(pool).await?.is_some() {
        return Err(AppError::conflict(
            "SCHOOL_UNIT_EXISTS",
            "Profil sekolah sudah terdaftar",
        ));
    }
    let status = validate_school_status(&dto.status)?;
    unit_repo::create_school_unit(pool, dto, &status).await?;
    get(pool).await
}

pub async fn update(
    pool: &PgPool,
    dto: &UpdateSchoolUnitDto,
) -> Result<SchoolUnitDetailResponseDto, AppError> {
    let unit_id = unit_repo::find_active_unit_id(pool).await?.ok_or_else(|| {
        AppError::not_found_code(
            "SCHOOL_UNIT_NOT_SET_UP",
            "Profil sekolah belum diisi. Admin dapat melengkapinya di menu Profil Sekolah.",
        )
    })?;
    let status = match dto.status.as_deref() {
        Some(raw) => Some(validate_school_status(raw)?),
        None => None,
    };
    unit_repo::update_school_unit(pool, unit_id, dto, status.as_deref()).await?;
    get(pool).await
}
