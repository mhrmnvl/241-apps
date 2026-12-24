use platform_core::error::AppError;
use platform_core::fields::{optional, parse_changed, parse_postal_code};
use platform_core::patch::PatchField;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::profiles::address_policy::{
    CanonicalRegion, CreateAddressDto, ProfileAddressResponseDto, UpdateAddressDto,
    any_region_name_changed, extract_region_code_tuple, validate_region_chain,
};
use crate::modules::profiles::repo::address_repo::{self, AddressFields};
use crate::modules::reference_data::repo as ref_repo;

async fn require_profile_id(pool: &PgPool, user_id: Uuid) -> Result<Uuid, AppError> {
    address_repo::find_profile_id_by_user_id(pool, user_id)
        .await?
        .ok_or_else(|| AppError::not_found("PROFILE_NOT_FOUND"))
}

pub async fn list(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<ProfileAddressResponseDto>, AppError> {
    let profile_id = require_profile_id(pool, user_id).await?;
    address_repo::list_by_profile_id(pool, profile_id).await
}

pub async fn add(
    pool: &PgPool,
    user_id: Uuid,
    dto: CreateAddressDto,
) -> Result<ProfileAddressResponseDto, AppError> {
    let profile_id = require_profile_id(pool, user_id).await?;
    let p = [
        opt_to_patch(dto.province_code),
        opt_to_patch(dto.regency_code),
        opt_to_patch(dto.district_code),
        opt_to_patch(dto.village_code),
    ];
    let canonical = resolve_canonical(pool, [&p[0], &p[1], &p[2], &p[3]]).await?;
    let mut fields = AddressFields {
        street: dto.street,
        rt: dto.rt,
        rw: dto.rw,
        village: dto.village,
        district: dto.district,
        city: dto.city,
        province: dto.province,
        province_code: None,
        regency_code: None,
        district_code: None,
        village_code: None,
        country: dto.country,
        postal_code: optional(Some(&dto.postal_code), parse_postal_code)
            .map_err(|e| e.at("postalCode"))?
            .unwrap_or_default(),
        is_primary: dto.is_primary,
        latitude: dto.latitude,
        longitude: dto.longitude,
    };
    if let Some(c) = canonical {
        apply_canonical(&mut fields, c);
    }
    if fields.is_primary {
        address_repo::clear_primary(pool, profile_id, None).await?;
    }
    address_repo::insert_address(pool, profile_id, &fields).await
}

pub async fn update(
    pool: &PgPool,
    user_id: Uuid,
    address_id: Uuid,
    dto: UpdateAddressDto,
) -> Result<ProfileAddressResponseDto, AppError> {
    let profile_id = require_profile_id(pool, user_id).await?;
    let cur = address_repo::find_for_profile(pool, address_id, profile_id)
        .await?
        .ok_or_else(|| AppError::not_found("ADDRESS_NOT_FOUND"))?;
    let refs = [
        &dto.province_code,
        &dto.regency_code,
        &dto.district_code,
        &dto.village_code,
    ];
    let canonical = resolve_canonical(pool, refs).await?;
    let clear_stale = canonical.is_none() && any_region_name_changed(&dto, &cur);
    let postal_code = match dto.postal_code.as_deref().map(str::trim) {
        None => cur.postal_code,
        Some("") => String::new(),
        Some(raw) => parse_changed(raw, Some(&cur.postal_code), parse_postal_code)
            .map_err(|e| e.at("postalCode"))?,
    };
    let mut fields = AddressFields {
        street: dto.street.unwrap_or(cur.street),
        rt: dto.rt.unwrap_or(cur.rt),
        rw: dto.rw.unwrap_or(cur.rw),
        village: dto.village.unwrap_or(cur.village),
        district: dto.district.unwrap_or(cur.district),
        city: dto.city.unwrap_or(cur.city),
        province: dto.province.unwrap_or(cur.province),
        province_code: (!clear_stale).then_some(cur.province_code).flatten(),
        regency_code: (!clear_stale).then_some(cur.regency_code).flatten(),
        district_code: (!clear_stale).then_some(cur.district_code).flatten(),
        village_code: (!clear_stale).then_some(cur.village_code).flatten(),
        country: dto.country.unwrap_or(cur.country),
        postal_code,
        is_primary: dto.is_primary.unwrap_or(cur.is_primary),
        latitude: apply_opt_f64(&dto.latitude, cur.latitude),
        longitude: apply_opt_f64(&dto.longitude, cur.longitude),
    };
    if let Some(c) = canonical {
        apply_canonical(&mut fields, c);
    }
    if fields.is_primary {
        address_repo::clear_primary(pool, profile_id, Some(address_id)).await?;
    }
    address_repo::update_address(pool, address_id, &fields).await
}

pub async fn remove(pool: &PgPool, user_id: Uuid, address_id: Uuid) -> Result<(), AppError> {
    let profile_id = require_profile_id(pool, user_id).await?;
    if address_repo::find_for_profile(pool, address_id, profile_id)
        .await?
        .is_none()
    {
        return Err(AppError::not_found("ADDRESS_NOT_FOUND"));
    }
    address_repo::soft_delete(pool, address_id).await
}

fn opt_to_patch(opt: Option<String>) -> PatchField<String> {
    opt.map_or(PatchField::Unchanged, PatchField::Set)
}

async fn resolve_canonical(
    pool: &PgPool,
    fields: [&PatchField<String>; 4],
) -> Result<Option<CanonicalRegion>, AppError> {
    let Some(codes) = extract_region_code_tuple(fields)? else {
        return Ok(None);
    };
    let rows = ref_repo::find_regions_by_codes(pool, &codes).await?;
    Ok(Some(validate_region_chain(&codes, &rows)?))
}

fn apply_canonical(fields: &mut AddressFields, c: CanonicalRegion) {
    fields.province = c.province;
    fields.city = c.city;
    fields.district = c.district;
    fields.village = c.village;
    fields.province_code = Some(c.province_code);
    fields.regency_code = Some(c.regency_code);
    fields.district_code = Some(c.district_code);
    fields.village_code = Some(c.village_code);
}

fn apply_opt_f64(field: &PatchField<f64>, current: Option<f64>) -> Option<f64> {
    match field {
        PatchField::Unchanged => current,
        PatchField::Clear => None,
        PatchField::Set(v) => Some(*v),
    }
}
