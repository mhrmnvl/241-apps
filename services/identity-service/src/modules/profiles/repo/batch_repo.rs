use std::collections::HashMap;

use chrono::NaiveDate;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::profiles::address_policy::ProfileAddressResponseDto;
use crate::modules::profiles::domain::ProfileSummaryResponseDto;

#[derive(FromRow)]
struct SummaryRow {
    user_id: Uuid,
    identifier: String,
    is_active: bool,
    name: String,
    gender: String,
    nik: String,
    avatar_storage_key: Option<String>,
    birth_place: String,
    birth_date: NaiveDate,
    email: Option<String>,
    phone: Option<String>,
    religion_name: Option<String>,
}

impl From<SummaryRow> for ProfileSummaryResponseDto {
    fn from(r: SummaryRow) -> Self {
        Self {
            user_id: r.user_id.to_string(),
            identifier: r.identifier,
            is_active: r.is_active,
            name: r.name,
            gender: r.gender,
            nik: r.nik,
            avatar_storage_key: r.avatar_storage_key,
            birth_place: r.birth_place,
            birth_date: r.birth_date,
            email: r.email,
            phone: r.phone,
            religion_name: r.religion_name,
        }
    }
}

#[derive(FromRow)]
struct UserAddressJoinRow {
    user_id: Uuid,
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

impl From<UserAddressJoinRow> for ProfileAddressResponseDto {
    fn from(r: UserAddressJoinRow) -> Self {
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

pub async fn find_summaries_by_user_ids(
    pool: &PgPool,
    user_ids: &[Uuid],
) -> Result<Vec<ProfileSummaryResponseDto>, AppError> {
    if user_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<SummaryRow> = sqlx::query_as(
        "SELECT p.user_id, u.identifier, u.is_active, p.name, p.gender, p.nik,
                f.storage_key AS avatar_storage_key, p.birth_place, p.birth_date,
                p.email, p.phone, r.name AS religion_name
         FROM profiles p
         JOIN users u ON u.id = p.user_id
         LEFT JOIN files f ON f.id = p.avatar_file_id AND f.deleted_at IS NULL
         LEFT JOIN religions r ON r.id = p.religion_id AND r.deleted_at IS NULL
         WHERE p.user_id = ANY($1)
         ORDER BY p.user_id ASC",
    )
    .bind(user_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub async fn find_user_ids_by_role(
    pool: &PgPool,
    role_code: &str,
) -> Result<Vec<String>, AppError> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT u.id
         FROM users u
         JOIN user_roles ur ON ur.user_id = u.id
         JOIN roles r ON r.id = ur.role_id
         WHERE r.code = $1
           AND u.is_active = true
           AND u.deleted_at IS NULL
         ORDER BY u.identifier ASC, u.id ASC",
    )
    .bind(role_code.trim())
    .fetch_all(pool)
    .await?;
    Ok(ids.into_iter().map(|u| u.to_string()).collect())
}

pub async fn find_addresses_by_user_ids(
    pool: &PgPool,
    user_ids: &[Uuid],
) -> Result<Vec<(String, Vec<ProfileAddressResponseDto>)>, AppError> {
    if user_ids.is_empty() {
        return Ok(Vec::new());
    }
    let profile_users: Vec<Uuid> = sqlx::query_scalar(
        "SELECT user_id FROM profiles WHERE user_id = ANY($1) ORDER BY user_id ASC",
    )
    .bind(user_ids)
    .fetch_all(pool)
    .await?;
    if profile_users.is_empty() {
        return Ok(Vec::new());
    }

    let rows: Vec<UserAddressJoinRow> = sqlx::query_as(
        "SELECT p.user_id, a.id, a.street, a.rt, a.rw, a.village, a.district, a.city,
                a.province, a.province_code, a.regency_code, a.district_code, a.village_code,
                a.country, a.postal_code, a.is_primary, a.latitude, a.longitude
         FROM addresses a
         JOIN profiles p ON p.id = a.profile_id
         WHERE p.user_id = ANY($1) AND a.deleted_at IS NULL
         ORDER BY p.user_id ASC, a.is_primary DESC, a.id ASC",
    )
    .bind(&profile_users)
    .fetch_all(pool)
    .await?;

    let mut map: HashMap<Uuid, Vec<ProfileAddressResponseDto>> = HashMap::new();
    for r in rows {
        let uid = r.user_id;
        map.entry(uid).or_default().push(r.into());
    }

    Ok(profile_users
        .into_iter()
        .map(|uid| {
            let addrs = map.remove(&uid).unwrap_or_default();
            (uid.to_string(), addrs)
        })
        .collect())
}
