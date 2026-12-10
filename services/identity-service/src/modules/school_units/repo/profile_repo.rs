use platform_core::error::AppError;
use sqlx::PgPool;

use super::unit_repo;
use crate::modules::school_units::domain::{
    SchoolUnitAddressPartsDto, SchoolUnitDetailResponseDto, SchoolUnitProfileResponseDto,
    SchoolUnitSocialMediaItemDto,
};
use crate::modules::school_units::sub_domain::SchoolUnitAddressResponseDto;

pub async fn fetch_first_school_profile(
    pool: &PgPool,
) -> Result<Option<SchoolUnitProfileResponseDto>, AppError> {
    let Some(detail) = unit_repo::fetch_first_school_unit_detail(pool).await? else {
        return Ok(None);
    };
    Ok(Some(detail_to_profile(detail)))
}

fn detail_to_profile(detail: SchoolUnitDetailResponseDto) -> SchoolUnitProfileResponseDto {
    let primary = detail
        .addresses
        .iter()
        .find(|a| a.is_primary)
        .or_else(|| detail.addresses.first());
    let (formatted, lat, lng, parts) = primary.map_or((None, None, None, None), format_addr_parts);
    let social_medias = detail
        .social_medias
        .into_iter()
        .filter_map(|s| {
            let username = s.username.filter(|u| !u.trim().is_empty())?;
            Some(SchoolUnitSocialMediaItemDto {
                name: s.social_media.name,
                base_url: s.social_media.base_url,
                username,
            })
        })
        .collect();
    SchoolUnitProfileResponseDto {
        name: detail.name,
        email: Some(detail.email),
        phone: Some(detail.phone),
        nsm: Some(detail.nsm),
        npsn: Some(detail.npsn),
        address: formatted,
        surname: Some(detail.surname),
        status: Some(detail.status),
        type_name: detail.unit_type.map(|t| t.name),
        website: Some(detail.website),
        latitude: lat,
        longitude: lng,
        address_parts: parts,
        social_medias,
    }
}

fn format_addr_parts(
    a: &SchoolUnitAddressResponseDto,
) -> (
    Option<String>,
    Option<f64>,
    Option<f64>,
    Option<SchoolUnitAddressPartsDto>,
) {
    let line = format!(
        "{} RT {} RW {}, {}, {}, {}, {} {}",
        a.street, a.rt, a.rw, a.village, a.district, a.city, a.province, a.postal_code
    );
    let parts = SchoolUnitAddressPartsDto {
        street: a.street.clone(),
        rt: a.rt.clone(),
        rw: a.rw.clone(),
        village: a.village.clone(),
        district: a.district.clone(),
        city: a.city.clone(),
        province: a.province.clone(),
        postal_code: a.postal_code.clone(),
    };
    (Some(line), a.latitude, a.longitude, Some(parts))
}
