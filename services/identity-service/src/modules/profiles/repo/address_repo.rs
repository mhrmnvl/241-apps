use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::profiles::address_policy::ProfileAddressResponseDto;

#[derive(FromRow)]
struct AddressRow {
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

pub struct AddressFields {
    pub street: String,
    pub rt: String,
    pub rw: String,
    pub village: String,
    pub district: String,
    pub city: String,
    pub province: String,
    pub province_code: Option<String>,
    pub regency_code: Option<String>,
    pub district_code: Option<String>,
    pub village_code: Option<String>,
    pub country: String,
    pub postal_code: String,
    pub is_primary: bool,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
}

const ADDR_COLS: &str = "id, street, rt, rw, village, district, city, province, province_code, regency_code, district_code, village_code, country, postal_code, is_primary, latitude, longitude";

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

pub async fn clear_primary(
    pool: &PgPool,
    profile_id: Uuid,
    except_id: Option<Uuid>,
) -> Result<(), AppError> {
    if let Some(ex) = except_id {
        sqlx::query("UPDATE addresses SET is_primary = false WHERE profile_id = $1 AND id <> $2 AND deleted_at IS NULL")
            .bind(profile_id).bind(ex).execute(pool).await?;
    } else {
        sqlx::query(
            "UPDATE addresses SET is_primary = false WHERE profile_id = $1 AND deleted_at IS NULL",
        )
        .bind(profile_id)
        .execute(pool)
        .await?;
    }
    Ok(())
}

pub async fn insert_address(
    pool: &PgPool,
    profile_id: Uuid,
    f: &AddressFields,
) -> Result<ProfileAddressResponseDto, AppError> {
    let sql = format!(
        "INSERT INTO addresses (profile_id, street, rt, rw, village, district, city, province, province_code, regency_code, district_code, village_code, country, postal_code, is_primary, latitude, longitude)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)
         RETURNING {ADDR_COLS}"
    );
    let row: AddressRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(profile_id)
        .bind(&f.street)
        .bind(&f.rt)
        .bind(&f.rw)
        .bind(&f.village)
        .bind(&f.district)
        .bind(&f.city)
        .bind(&f.province)
        .bind(&f.province_code)
        .bind(&f.regency_code)
        .bind(&f.district_code)
        .bind(&f.village_code)
        .bind(&f.country)
        .bind(&f.postal_code)
        .bind(f.is_primary)
        .bind(f.latitude)
        .bind(f.longitude)
        .fetch_one(pool)
        .await?;
    Ok(row.into())
}

pub async fn update_address(
    pool: &PgPool,
    address_id: Uuid,
    f: &AddressFields,
) -> Result<ProfileAddressResponseDto, AppError> {
    let sql = format!(
        "UPDATE addresses
         SET street = $1, rt = $2, rw = $3, village = $4, district = $5, city = $6, province = $7,
             province_code = $8, regency_code = $9, district_code = $10, village_code = $11,
             country = $12, postal_code = $13, is_primary = $14, latitude = $15, longitude = $16
         WHERE id = $17 AND deleted_at IS NULL
         RETURNING {ADDR_COLS}"
    );
    let row: AddressRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(&f.street)
        .bind(&f.rt)
        .bind(&f.rw)
        .bind(&f.village)
        .bind(&f.district)
        .bind(&f.city)
        .bind(&f.province)
        .bind(&f.province_code)
        .bind(&f.regency_code)
        .bind(&f.district_code)
        .bind(&f.village_code)
        .bind(&f.country)
        .bind(&f.postal_code)
        .bind(f.is_primary)
        .bind(f.latitude)
        .bind(f.longitude)
        .bind(address_id)
        .fetch_one(pool)
        .await?;
    Ok(row.into())
}

pub async fn soft_delete(pool: &PgPool, address_id: Uuid) -> Result<(), AppError> {
    sqlx::query("UPDATE addresses SET deleted_at = now(), is_primary = false WHERE id = $1")
        .bind(address_id)
        .execute(pool)
        .await?;
    Ok(())
}
