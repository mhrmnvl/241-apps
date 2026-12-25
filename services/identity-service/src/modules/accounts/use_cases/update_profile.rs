use platform_core::error::AppError;
use platform_core::fields::{Parser, optional, parse_changed, parse_email, parse_nik, parse_phone};
use platform_core::gender::UserGender;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::accounts::domain::{AccountProfileResponseDto, UpdateAccountProfileDto};
use crate::modules::accounts::repo::{commands, queries};
use crate::modules::profiles::domain::require_date;

pub async fn execute(
    pool: &PgPool,
    user_id: Uuid,
    dto: &UpdateAccountProfileDto,
) -> Result<AccountProfileResponseDto, AppError> {
    if !queries::user_exists(pool, user_id).await? {
        return Err(AppError::not_found("ACCOUNT_NOT_FOUND"));
    }
    let existing = queries::find_account_profile(pool, user_id).await?;
    let (name, nik, gender, birth_place, birth_date, email, phone) = match existing {
        Some(cur) => merge_existing(cur, dto)?,
        None => require_new_profile(dto)?,
    };
    commands::upsert_account_profile(
        pool,
        user_id,
        &name,
        &nik,
        &gender,
        &birth_place,
        birth_date,
        email.as_deref(),
        phone.as_deref(),
    )
    .await
}

type MergedProfile = (
    String,
    String,
    String,
    String,
    jiff::civil::Date,
    Option<String>,
    Option<String>,
);

fn merge_existing(
    cur: AccountProfileResponseDto,
    dto: &UpdateAccountProfileDto,
) -> Result<MergedProfile, AppError> {
    let gender = match dto.gender.as_deref() {
        Some(g) => g.parse::<UserGender>()?.to_string(),
        None => cur.gender,
    };
    let birth_date = match dto.birth_date.as_deref() {
        Some(raw) => require_date(raw)?,
        None => cur.birth_date,
    };
    let nik = match dto.nik.as_deref() {
        Some(raw) => parse_changed(raw, Some(&cur.nik), parse_nik).map_err(|e| e.at("nik"))?,
        None => cur.nik,
    };
    let email = merge_contact(dto.email.as_deref(), cur.email, parse_email, "email")?;
    let phone = merge_contact(dto.phone.as_deref(), cur.phone, parse_phone, "phone")?;
    Ok((
        dto.name
            .as_deref()
            .map_or(cur.name, |s| s.trim().to_owned()),
        nik,
        gender,
        dto.birth_place
            .as_deref()
            .map_or(cur.birth_place, |s| s.trim().to_owned()),
        birth_date,
        email,
        phone,
    ))
}

fn merge_contact(
    raw: Option<&str>,
    stored: Option<String>,
    parse: Parser,
    field: &str,
) -> Result<Option<String>, AppError> {
    match raw.map(str::trim) {
        None => Ok(stored),
        Some("") => Ok(None),
        Some(value) => parse_changed(value, stored.as_deref(), parse)
            .map(Some)
            .map_err(|e| e.at(field)),
    }
}

fn require_new_profile(dto: &UpdateAccountProfileDto) -> Result<MergedProfile, AppError> {
    let missing = || AppError::bad_request("PROFILE_REQUIRED");
    let name = dto
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(missing)?;
    let nik = parse_nik(dto.nik.as_deref().ok_or_else(missing)?).map_err(|e| e.at("nik"))?;
    let gender = dto
        .gender
        .as_deref()
        .ok_or_else(missing)?
        .parse::<UserGender>()?;
    let birth_place = dto
        .birth_place
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(missing)?;
    let birth_date = require_date(dto.birth_date.as_deref().ok_or_else(missing)?)?;
    Ok((
        name.to_owned(),
        nik,
        gender.to_string(),
        birth_place.to_owned(),
        birth_date,
        optional(dto.email.as_deref(), parse_email).map_err(|e| e.at("email"))?,
        optional(dto.phone.as_deref(), parse_phone).map_err(|e| e.at("phone"))?,
    ))
}
