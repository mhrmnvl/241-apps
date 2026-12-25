use platform_core::error::AppError;
use platform_core::fields::{parse_changed, parse_email, parse_npsn};
use sqlx::PgPool;

use crate::modules::school_units::domain::{
    CreateSchoolUnitDto, SchoolUnitDetailResponseDto, UpdateSchoolUnitDto, validate_school_status,
};
use crate::modules::school_units::repo::unit_repo;

pub async fn get(pool: &PgPool) -> Result<SchoolUnitDetailResponseDto, AppError> {
    unit_repo::fetch_first_school_unit_detail(pool)
        .await?
        .ok_or_else(|| AppError::not_found("SCHOOL_UNIT_NOT_SET_UP"))
}

pub async fn create(
    pool: &PgPool,
    mut dto: CreateSchoolUnitDto,
) -> Result<SchoolUnitDetailResponseDto, AppError> {
    if unit_repo::find_active_unit_id(pool).await?.is_some() {
        return Err(AppError::conflict("SCHOOL_UNIT_EXISTS"));
    }
    let status = validate_school_status(&dto.status)?;
    dto.npsn = parse_npsn(&dto.npsn).map_err(|e| e.at("npsn"))?;
    dto.email = parse_email(&dto.email).map_err(|e| e.at("email"))?;
    unit_repo::create_school_unit(pool, &dto, &status).await?;
    get(pool).await
}

pub async fn update(
    pool: &PgPool,
    mut dto: UpdateSchoolUnitDto,
) -> Result<SchoolUnitDetailResponseDto, AppError> {
    let unit_id = unit_repo::find_active_unit_id(pool)
        .await?
        .ok_or_else(|| AppError::not_found("SCHOOL_UNIT_NOT_SET_UP"))?;
    let stored = get(pool).await?;
    dto.npsn = dto
        .npsn
        .map(|raw| parse_changed(&raw, Some(&stored.npsn), parse_npsn))
        .transpose()
        .map_err(|e| e.at("npsn"))?;
    dto.email = dto
        .email
        .map(|raw| parse_changed(&raw, Some(&stored.email), parse_email))
        .transpose()
        .map_err(|e| e.at("email"))?;
    let status = match dto.status.as_deref() {
        Some(raw) => Some(validate_school_status(raw)?),
        None => None,
    };
    unit_repo::update_school_unit(pool, unit_id, &dto, status.as_deref()).await?;
    get(pool).await
}
