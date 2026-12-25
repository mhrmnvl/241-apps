use platform_core::error::AppError;
use platform_core::fields::{optional, parse_email, parse_nik, parse_phone};
use platform_core::gender::UserGender;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::accounts::domain::{
    AccountProvisionResultResponseDto, ProvisionAccountDto, ProvisionAccountProfileDto,
};
use crate::modules::accounts::repo::{commands, queries};
use crate::modules::profiles::domain::require_date;
use crate::shared::password::validate_provisioned_hash;

pub async fn execute(
    pool: &PgPool,
    dto: &ProvisionAccountDto,
) -> Result<AccountProvisionResultResponseDto, AppError> {
    let username = check_username(&dto.username)?;
    validate_provisioned_hash(&dto.password_hash)?;
    let id = dto.id.unwrap_or_else(Uuid::new_v4);
    if is_made(pool, id, username).await? {
        return Ok(AccountProvisionResultResponseDto { id: id.to_string() });
    }
    if queries::username_exists(pool, username).await? {
        return Err(AppError::conflict("USER_USERNAME_EXISTS"));
    }

    let profile_owned = if let Some(ref p) = dto.profile {
        let birth_date = require_date(&p.birth_date)?;
        let gender = p.gender.parse::<UserGender>()?.as_str();
        Some((p, birth_date, gender, check_contact(p)?))
    } else {
        None
    };

    let params = profile_owned
        .as_ref()
        .map(
            |(p, birth_date, gender, contact)| commands::ProvisionProfileParams {
                name: p.name.trim(),
                nik: &contact.nik,
                gender,
                birth_place: p.birth_place.trim(),
                birth_date: *birth_date,
                email: contact.email.as_deref(),
                phone: contact.phone.as_deref(),
                address: p.address.as_ref(),
            },
        );

    let made = commands::provision_account_tx(
        pool,
        id,
        username,
        &dto.password_hash,
        dto.role_code.as_deref(),
        params.as_ref(),
    )
    .await;
    if let Err(err) = made
        && !is_made(pool, id, username).await?
    {
        return Err(err);
    }
    Ok(AccountProvisionResultResponseDto { id: id.to_string() })
}

struct Contact {
    nik: String,
    email: Option<String>,
    phone: Option<String>,
}

fn check_contact(profile: &ProvisionAccountProfileDto) -> Result<Contact, AppError> {
    Ok(Contact {
        nik: parse_nik(&profile.nik).map_err(|e| e.at("nik"))?,
        email: optional(profile.email.as_deref(), parse_email).map_err(|e| e.at("email"))?,
        phone: optional(profile.phone.as_deref(), parse_phone).map_err(|e| e.at("phone"))?,
    })
}

fn check_username(username: &str) -> Result<&str, AppError> {
    let username = username.trim();
    if username.len() < 3 || username.len() > 100 {
        return Err(AppError::bad_request("FIELD_LENGTH_OUT_OF_RANGE")
            .with("field", "username")
            .with("min", 3)
            .with("max", 100));
    }
    Ok(username)
}

async fn is_made(pool: &PgPool, id: Uuid, username: &str) -> Result<bool, AppError> {
    let account = queries::find_account_summary(pool, id).await?;
    Ok(account.is_some_and(|made| made.username == username))
}
