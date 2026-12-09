use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::accounts::domain::{AccountProfileResponseDto, UpdateAccountProfileDto};
use crate::modules::accounts::repo::{commands, queries};
use crate::modules::profiles::domain::{parse_flexible_date, validate_gender};

pub async fn execute(
    pool: &PgPool,
    user_id: Uuid,
    dto: &UpdateAccountProfileDto,
) -> Result<AccountProfileResponseDto, AppError> {
    if !queries::user_exists(pool, user_id).await? {
        return Err(AppError::not_found("Account not found"));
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
    chrono::NaiveDate,
    Option<String>,
    Option<String>,
);

fn merge_existing(
    cur: AccountProfileResponseDto,
    dto: &UpdateAccountProfileDto,
) -> Result<MergedProfile, AppError> {
    let gender = match dto.gender.as_deref() {
        Some(g) => validate_gender(g)?.to_owned(),
        None => cur.gender,
    };
    let birth_date = match dto.birth_date.as_deref() {
        Some(raw) => parse_flexible_date(raw)?,
        None => cur.birth_date,
    };
    Ok((
        dto.name
            .as_deref()
            .map_or(cur.name, |s| s.trim().to_owned()),
        dto.nik.as_deref().map_or(cur.nik, |s| s.trim().to_owned()),
        gender,
        dto.birth_place
            .as_deref()
            .map_or(cur.birth_place, |s| s.trim().to_owned()),
        birth_date,
        dto.email.as_ref().map_or(cur.email, |s| non_empty(s)),
        dto.phone.as_ref().map_or(cur.phone, |s| non_empty(s)),
    ))
}

fn require_new_profile(dto: &UpdateAccountProfileDto) -> Result<MergedProfile, AppError> {
    let missing = || {
        AppError::bad_request(
            "This account has no profile yet — creating one requires name, nik, gender, birthPlace, and birthDate.",
        )
    };
    let name = dto
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(missing)?;
    let nik = dto
        .nik
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(missing)?;
    let gender = validate_gender(dto.gender.as_deref().ok_or_else(missing)?)?;
    let birth_place = dto
        .birth_place
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(missing)?;
    let birth_date = parse_flexible_date(dto.birth_date.as_deref().ok_or_else(missing)?)?;
    Ok((
        name.to_owned(),
        nik.to_owned(),
        gender.to_owned(),
        birth_place.to_owned(),
        birth_date,
        dto.email.as_deref().and_then(non_empty),
        dto.phone.as_deref().and_then(non_empty),
    ))
}

fn non_empty(s: &str) -> Option<String> {
    let trimmed = s.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}
