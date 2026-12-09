use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::domain::{
    SchoolUnitAddressPartsDto, SchoolUnitProfileResponseDto, SchoolUnitSocialMediaItemDto,
};

#[derive(FromRow)]
struct SchoolUnitRow {
    id: Uuid,
    name: String,
    surname: String,
    nsm: String,
    npsn: String,
    status: String,
    phone: String,
    email: String,
    website: String,
    type_name: Option<String>,
}

#[derive(FromRow)]
struct SchoolAddressRow {
    street: String,
    rt: String,
    rw: String,
    village: String,
    district: String,
    city: String,
    province: String,
    postal_code: String,
    latitude: Option<f64>,
    longitude: Option<f64>,
}

#[derive(FromRow)]
struct SocialRow {
    name: String,
    base_url: String,
    username: String,
}

pub async fn fetch_first_school_profile(
    pool: &PgPool,
) -> Result<Option<SchoolUnitProfileResponseDto>, AppError> {
    let unit: Option<SchoolUnitRow> = sqlx::query_as(
        "SELECT su.id, su.name, su.surname, su.nsm, su.npsn, su.status, su.phone, su.email,
                su.website, sut.name AS type_name
         FROM school_units su
         LEFT JOIN school_unit_types sut ON sut.id = su.type_id
         WHERE su.deleted_at IS NULL
         ORDER BY su.id ASC
         LIMIT 1",
    )
    .fetch_optional(pool)
    .await?;
    let Some(u) = unit else {
        return Ok(None);
    };
    let addr: Option<SchoolAddressRow> = sqlx::query_as(
        "SELECT street, rt, rw, village, district, city, province, postal_code, latitude, longitude
         FROM addresses
         WHERE school_unit_id = $1 AND deleted_at IS NULL
         ORDER BY is_primary DESC, id ASC
         LIMIT 1",
    )
    .bind(u.id)
    .fetch_optional(pool)
    .await?;
    let socials: Vec<SocialRow> = sqlx::query_as(
        "SELECT sm.name, sm.base_url, susm.username
         FROM school_unit_social_medias susm
         JOIN social_medias sm ON sm.id = susm.social_media_id
         WHERE susm.school_unit_id = $1
           AND susm.deleted_at IS NULL
           AND sm.deleted_at IS NULL
           AND susm.username IS NOT NULL
           AND btrim(susm.username) <> ''
         ORDER BY sm.name ASC",
    )
    .bind(u.id)
    .fetch_all(pool)
    .await?;

    Ok(Some(assemble_profile(u, addr, socials)))
}

fn assemble_profile(
    u: SchoolUnitRow,
    addr: Option<SchoolAddressRow>,
    socials: Vec<SocialRow>,
) -> SchoolUnitProfileResponseDto {
    let (formatted, lat, lng, parts) = match addr {
        Some(a) => {
            let line = format!(
                "{} RT {} RW {}, {}, {}, {}, {} {}",
                a.street, a.rt, a.rw, a.village, a.district, a.city, a.province, a.postal_code
            );
            let p = SchoolUnitAddressPartsDto {
                street: a.street,
                rt: a.rt,
                rw: a.rw,
                village: a.village,
                district: a.district,
                city: a.city,
                province: a.province,
                postal_code: a.postal_code,
            };
            (Some(line), a.latitude, a.longitude, Some(p))
        }
        None => (None, None, None, None),
    };
    SchoolUnitProfileResponseDto {
        name: u.name,
        email: Some(u.email),
        phone: Some(u.phone),
        nsm: Some(u.nsm),
        npsn: Some(u.npsn),
        address: formatted,
        surname: Some(u.surname),
        status: Some(u.status),
        type_name: u.type_name,
        website: Some(u.website),
        latitude: lat,
        longitude: lng,
        address_parts: parts,
        social_medias: socials
            .into_iter()
            .map(|s| SchoolUnitSocialMediaItemDto {
                name: s.name,
                base_url: s.base_url,
                username: s.username,
            })
            .collect(),
    }
}
