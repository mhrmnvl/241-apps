use service_kit::error::AppError;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::address_repo::{ADDR_COLS, AddressRow};
use crate::modules::profiles::address_policy::ProfileAddressResponseDto;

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

async fn clear_other_primaries(
    conn: &mut PgConnection,
    profile_id: Uuid,
    kept_id: Option<Uuid>,
) -> Result<(), AppError> {
    sqlx::query("SELECT id FROM profiles WHERE id = $1 FOR NO KEY UPDATE")
        .bind(profile_id)
        .execute(&mut *conn)
        .await?;
    sqlx::query(
        "UPDATE addresses SET is_primary = false
         WHERE profile_id = $1 AND id IS DISTINCT FROM $2 AND is_primary AND deleted_at IS NULL",
    )
    .bind(profile_id)
    .bind(kept_id)
    .execute(conn)
    .await?;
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
    let mut tx = pool.begin().await?;
    if f.is_primary {
        clear_other_primaries(&mut tx, profile_id, None).await?;
    }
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
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(row.into())
}

pub async fn update_address(
    pool: &PgPool,
    profile_id: Uuid,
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
    let mut tx = pool.begin().await?;
    if f.is_primary {
        clear_other_primaries(&mut tx, profile_id, Some(address_id)).await?;
    }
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
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(row.into())
}

pub async fn soft_delete(pool: &PgPool, address_id: Uuid) -> Result<(), AppError> {
    sqlx::query("UPDATE addresses SET deleted_at = now(), is_primary = false WHERE id = $1")
        .bind(address_id)
        .execute(pool)
        .await?;
    Ok(())
}
