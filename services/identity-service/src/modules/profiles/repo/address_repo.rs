use service_kit::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::profiles::address_policy::ProfileAddressResponseDto;

#[derive(FromRow)]
pub(super) struct AddressRow {
    id: Uuid,
    street: String,
    rt: String,
    rw: String,
    village: String,
    district: String,
    city: String,
    province: String,
    province_code: Option<String>,
    regency_code: Option<String>,
    district_code: Option<String>,
    village_code: Option<String>,
    country: String,
    postal_code: String,
    is_primary: bool,
    latitude: Option<f64>,
    longitude: Option<f64>,
}

impl From<AddressRow> for ProfileAddressResponseDto {
    fn from(r: AddressRow) -> Self {
        Self {
            id: r.id.to_string(),
            street: r.street,
            rt: r.rt,
            rw: r.rw,
            village: r.village,
            district: r.district,
            city: r.city,
            province: r.province,
            province_code: r.province_code,
            regency_code: r.regency_code,
            district_code: r.district_code,
            village_code: r.village_code,
            country: r.country,
            postal_code: r.postal_code,
            is_primary: r.is_primary,
            latitude: r.latitude,
            longitude: r.longitude,
        }
    }
}

pub(super) const ADDR_COLS: &str = "id, street, rt, rw, village, district, city, province, province_code, regency_code, district_code, village_code, country, postal_code, is_primary, latitude, longitude";

pub async fn find_profile_id_by_user_id(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    let id: Option<Uuid> = sqlx::query_scalar("SELECT id FROM profiles WHERE user_id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await?;
    Ok(id)
}

pub async fn list_by_profile_id(
    pool: &PgPool,
    profile_id: Uuid,
) -> Result<Vec<ProfileAddressResponseDto>, AppError> {
    let sql = format!(
        "SELECT {ADDR_COLS} FROM addresses WHERE profile_id = $1 AND deleted_at IS NULL ORDER BY is_primary DESC, id ASC"
    );
    let rows: Vec<AddressRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(profile_id)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub async fn find_for_profile(
    pool: &PgPool,
    address_id: Uuid,
    profile_id: Uuid,
) -> Result<Option<ProfileAddressResponseDto>, AppError> {
    let sql = format!(
        "SELECT {ADDR_COLS} FROM addresses WHERE id = $1 AND profile_id = $2 AND deleted_at IS NULL"
    );
    let row: Option<AddressRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(address_id)
        .bind(profile_id)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(Into::into))
}
