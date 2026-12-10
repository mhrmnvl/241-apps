use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::profiles::address_policy::{CreateAddressDto, UpdateAddressDto};
use crate::modules::school_units::sub_domain::SchoolUnitAddressResponseDto;

#[derive(FromRow)]
struct AddrRow {
    id: Uuid,
    school_unit_id: Option<Uuid>,
    profile_id: Option<Uuid>,
    street: String,
    rt: String,
    rw: String,
    village: String,
    district: String,
    city: String,
    province: String,
    country: String,
    postal_code: String,
    is_primary: bool,
    latitude: Option<f64>,
    longitude: Option<f64>,
    province_code: Option<String>,
    regency_code: Option<String>,
    district_code: Option<String>,
    village_code: Option<String>,
}

impl From<AddrRow> for SchoolUnitAddressResponseDto {
    fn from(r: AddrRow) -> Self {
        Self {
            id: r.id.to_string(),
            school_unit_id: r.school_unit_id.map(|u| u.to_string()),
            profile_id: r.profile_id.map(|u| u.to_string()),
            street: r.street,
            rt: r.rt,
            rw: r.rw,
            village: r.village,
            district: r.district,
            city: r.city,
            province: r.province,
            country: r.country,
            postal_code: r.postal_code,
            is_primary: r.is_primary,
            latitude: r.latitude,
            longitude: r.longitude,
            province_code: r.province_code,
            regency_code: r.regency_code,
            district_code: r.district_code,
            village_code: r.village_code,
        }
    }
}

pub async fn list_unit_addresses(
    pool: &PgPool,
    unit_id: Uuid,
) -> Result<Vec<SchoolUnitAddressResponseDto>, AppError> {
    let rows: Vec<AddrRow> = sqlx::query_as(
        "SELECT id, school_unit_id, profile_id, street, rt, rw, village, district, city,
                province, country, postal_code, is_primary, latitude, longitude,
                province_code, regency_code, district_code, village_code
         FROM addresses
         WHERE school_unit_id = $1 AND deleted_at IS NULL
         ORDER BY is_primary DESC, id ASC",
    )
    .bind(unit_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub async fn find_primary_address(
    pool: &PgPool,
    unit_id: Uuid,
) -> Result<Option<SchoolUnitAddressResponseDto>, AppError> {
    let row: Option<AddrRow> = sqlx::query_as(
        "SELECT id, school_unit_id, profile_id, street, rt, rw, village, district, city,
                province, country, postal_code, is_primary, latitude, longitude,
                province_code, regency_code, district_code, village_code
         FROM addresses
         WHERE school_unit_id = $1 AND deleted_at IS NULL
         ORDER BY is_primary DESC, id ASC
         LIMIT 1",
    )
    .bind(unit_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

pub async fn create_unit_address(
    pool: &PgPool,
    unit_id: Uuid,
    dto: &CreateAddressDto,
) -> Result<SchoolUnitAddressResponseDto, AppError> {
    let row: AddrRow = sqlx::query_as(
        "INSERT INTO addresses (
            school_unit_id, street, rt, rw, village, district, city, province,
            country, postal_code, province_code, regency_code, district_code, village_code,
            is_primary, latitude, longitude
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, true, $15, $16)
         RETURNING id, school_unit_id, profile_id, street, rt, rw, village, district, city,
                   province, country, postal_code, is_primary, latitude, longitude,
                   province_code, regency_code, district_code, village_code",
    )
    .bind(unit_id)
    .bind(dto.street.trim())
    .bind(dto.rt.trim())
    .bind(dto.rw.trim())
    .bind(dto.village.trim())
    .bind(dto.district.trim())
    .bind(dto.city.trim())
    .bind(dto.province.trim())
    .bind(dto.country.trim())
    .bind(dto.postal_code.trim())
    .bind(dto.province_code.as_deref())
    .bind(dto.regency_code.as_deref())
    .bind(dto.district_code.as_deref())
    .bind(dto.village_code.as_deref())
    .bind(dto.latitude)
    .bind(dto.longitude)
    .fetch_one(pool)
    .await?;
    Ok(row.into())
}

pub async fn update_unit_address(
    pool: &PgPool,
    address_id: Uuid,
    dto: &UpdateAddressDto,
) -> Result<SchoolUnitAddressResponseDto, AppError> {
    let (set_pc, pc) = unpack_str(&dto.province_code);
    let (set_rc, rc) = unpack_str(&dto.regency_code);
    let (set_dc, dc) = unpack_str(&dto.district_code);
    let (set_vc, vc) = unpack_str(&dto.village_code);
    let (set_lat, lat) = unpack_f64(&dto.latitude);
    let (set_lng, lng) = unpack_f64(&dto.longitude);
    let row: AddrRow = sqlx::query_as(
        "UPDATE addresses
         SET street = COALESCE($2, street), rt = COALESCE($3, rt), rw = COALESCE($4, rw),
             village = COALESCE($5, village), district = COALESCE($6, district),
             city = COALESCE($7, city), province = COALESCE($8, province),
             country = COALESCE($9, country), postal_code = COALESCE($10, postal_code),
             province_code = CASE WHEN $11 THEN $12 ELSE province_code END,
             regency_code = CASE WHEN $13 THEN $14 ELSE regency_code END,
             district_code = CASE WHEN $15 THEN $16 ELSE district_code END,
             village_code = CASE WHEN $17 THEN $18 ELSE village_code END,
             latitude = CASE WHEN $19 THEN $20 ELSE latitude END,
             longitude = CASE WHEN $21 THEN $22 ELSE longitude END
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id, school_unit_id, profile_id, street, rt, rw, village, district, city,
                   province, country, postal_code, is_primary, latitude, longitude,
                   province_code, regency_code, district_code, village_code",
    )
    .bind(address_id)
    .bind(dto.street.as_deref().map(str::trim))
    .bind(dto.rt.as_deref().map(str::trim))
    .bind(dto.rw.as_deref().map(str::trim))
    .bind(dto.village.as_deref().map(str::trim))
    .bind(dto.district.as_deref().map(str::trim))
    .bind(dto.city.as_deref().map(str::trim))
    .bind(dto.province.as_deref().map(str::trim))
    .bind(dto.country.as_deref().map(str::trim))
    .bind(dto.postal_code.as_deref().map(str::trim))
    .bind(set_pc)
    .bind(pc)
    .bind(set_rc)
    .bind(rc)
    .bind(set_dc)
    .bind(dc)
    .bind(set_vc)
    .bind(vc)
    .bind(set_lat)
    .bind(lat)
    .bind(set_lng)
    .bind(lng)
    .fetch_one(pool)
    .await?;
    Ok(row.into())
}

pub async fn soft_delete_unit_address(pool: &PgPool, address_id: Uuid) -> Result<(), AppError> {
    sqlx::query("UPDATE addresses SET deleted_at = now() WHERE id = $1 AND deleted_at IS NULL")
        .bind(address_id)
        .execute(pool)
        .await?;
    Ok(())
}

fn unpack_str(field: &PatchField<String>) -> (bool, Option<&str>) {
    match field {
        PatchField::Unchanged => (false, None),
        PatchField::Clear => (true, None),
        PatchField::Set(v) => (true, Some(v.as_str())),
    }
}

fn unpack_f64(field: &PatchField<f64>) -> (bool, Option<f64>) {
    match field {
        PatchField::Unchanged => (false, None),
        PatchField::Clear => (true, None),
        PatchField::Set(v) => (true, Some(*v)),
    }
}
