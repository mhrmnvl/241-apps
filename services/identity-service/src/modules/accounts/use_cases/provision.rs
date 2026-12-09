use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::accounts::domain::{AccountProvisionResultResponseDto, ProvisionAccountDto};
use crate::modules::accounts::repo::{commands, queries};
use crate::modules::profiles::domain::{parse_flexible_date, validate_gender};
use crate::shared::password::validate_provisioned_hash;

pub async fn execute(
    pool: &PgPool,
    dto: &ProvisionAccountDto,
) -> Result<AccountProvisionResultResponseDto, AppError> {
    let identifier = dto.identifier.trim();
    if identifier.len() < 3 || identifier.len() > 100 {
        return Err(AppError::bad_request(
            "Identifier harus 3 sampai 100 karakter",
        ));
    }
    validate_provisioned_hash(&dto.password_hash)?;
    if queries::identifier_exists(pool, identifier).await? {
        return Err(AppError::conflict(
            "DUPLICATE_IDENTIFIER",
            format!("Identifier {identifier} already in use"),
        ));
    }

    let profile_owned = if let Some(ref p) = dto.profile {
        let birth_date = parse_flexible_date(&p.birth_date)?;
        let gender = validate_gender(&p.gender)?;
        Some((p, birth_date, gender))
    } else {
        None
    };

    let params =
        profile_owned
            .as_ref()
            .map(|(p, birth_date, gender)| commands::ProvisionProfileParams {
                name: p.name.trim(),
                nik: p.nik.trim(),
                gender,
                birth_place: p.birth_place.trim(),
                birth_date: *birth_date,
                email: p.email.as_deref().map(str::trim).filter(|s| !s.is_empty()),
                phone: p.phone.as_deref().map(str::trim).filter(|s| !s.is_empty()),
                address: p.address.as_ref(),
            });

    let id = commands::provision_account_tx(
        pool,
        identifier,
        &dto.password_hash,
        dto.role_code.as_deref(),
        params.as_ref(),
    )
    .await?;
    Ok(AccountProvisionResultResponseDto { id: id.to_string() })
}
