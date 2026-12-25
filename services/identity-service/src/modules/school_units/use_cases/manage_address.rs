use platform_core::error::AppError;
use platform_core::fields::{parse_changed, parse_postal_code};
use platform_core::patch::PatchField;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::profiles::address_policy::{
    CreateAddressDto, UpdateAddressDto, extract_region_code_tuple, validate_region_chain,
};
use crate::modules::reference_data::repo as ref_repo;
use crate::modules::school_units::repo::{address_repo, unit_repo};
use crate::modules::school_units::sub_domain::SchoolUnitAddressResponseDto;

pub async fn get(pool: &PgPool) -> Result<Option<SchoolUnitAddressResponseDto>, AppError> {
    let unit_id = require_unit_id(pool).await?;
    address_repo::find_primary_address(pool, unit_id).await
}

pub async fn create(
    pool: &PgPool,
    mut dto: CreateAddressDto,
) -> Result<SchoolUnitAddressResponseDto, AppError> {
    let unit_id = require_unit_id(pool).await?;
    if address_repo::find_primary_address(pool, unit_id)
        .await?
        .is_some()
    {
        return Err(AppError::conflict("SCHOOL_UNIT_ADDRESS_EXISTS"));
    }
    dto.postal_code = parse_postal_code(&dto.postal_code).map_err(|e| e.at("postalCode"))?;
    let fields = [
        opt_to_patch(dto.province_code.as_deref()),
        opt_to_patch(dto.regency_code.as_deref()),
        opt_to_patch(dto.district_code.as_deref()),
        opt_to_patch(dto.village_code.as_deref()),
    ];
    if let Some(codes) =
        extract_region_code_tuple([&fields[0], &fields[1], &fields[2], &fields[3]])?
    {
        let rows = ref_repo::find_regions_by_codes(pool, &codes).await?;
        let canonical = validate_region_chain(&codes, &rows)?;
        dto.province_code = Some(canonical.province_code);
        dto.regency_code = Some(canonical.regency_code);
        dto.district_code = Some(canonical.district_code);
        dto.village_code = Some(canonical.village_code);
        dto.province = canonical.province;
        dto.city = canonical.city;
        dto.district = canonical.district;
        dto.village = canonical.village;
    }
    address_repo::create_unit_address(pool, unit_id, &dto).await
}

pub async fn update(
    pool: &PgPool,
    mut dto: UpdateAddressDto,
) -> Result<SchoolUnitAddressResponseDto, AppError> {
    let unit_id = require_unit_id(pool).await?;
    let current = address_repo::find_primary_address(pool, unit_id)
        .await?
        .ok_or_else(|| AppError::not_found("SCHOOL_ADDRESS_NOT_FOUND"))?;
    let address_id =
        Uuid::parse_str(&current.id).map_err(|_| AppError::internal("Invalid address UUID"))?;
    dto.postal_code = dto
        .postal_code
        .map(|raw| parse_changed(&raw, Some(&current.postal_code), parse_postal_code))
        .transpose()
        .map_err(|e| e.at("postalCode"))?;
    if let Some(codes) = extract_region_code_tuple([
        &dto.province_code,
        &dto.regency_code,
        &dto.district_code,
        &dto.village_code,
    ])? {
        let rows = ref_repo::find_regions_by_codes(pool, &codes).await?;
        let canonical = validate_region_chain(&codes, &rows)?;
        dto.province_code = PatchField::Set(canonical.province_code);
        dto.regency_code = PatchField::Set(canonical.regency_code);
        dto.district_code = PatchField::Set(canonical.district_code);
        dto.village_code = PatchField::Set(canonical.village_code);
        dto.province = Some(canonical.province);
        dto.city = Some(canonical.city);
        dto.district = Some(canonical.district);
        dto.village = Some(canonical.village);
    }
    address_repo::update_unit_address(pool, address_id, &dto).await
}

pub async fn remove(pool: &PgPool) -> Result<(), AppError> {
    let unit_id = require_unit_id(pool).await?;
    let current = address_repo::find_primary_address(pool, unit_id)
        .await?
        .ok_or_else(|| AppError::not_found("SCHOOL_ADDRESS_NOT_FOUND"))?;
    let address_id =
        Uuid::parse_str(&current.id).map_err(|_| AppError::internal("Invalid address UUID"))?;
    address_repo::soft_delete_unit_address(pool, address_id).await
}

async fn require_unit_id(pool: &PgPool) -> Result<Uuid, AppError> {
    unit_repo::find_active_unit_id(pool)
        .await?
        .ok_or_else(|| AppError::not_found("SCHOOL_UNIT_NOT_SET_UP"))
}

fn opt_to_patch(val: Option<&str>) -> PatchField<String> {
    match val {
        Some(v) => PatchField::Set(v.to_owned()),
        None => PatchField::Unchanged,
    }
}
