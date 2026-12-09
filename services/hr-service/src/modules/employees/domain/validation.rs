use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use super::inputs::{
    CreateEmployeeInput, UpdateEmployeeInput, UpdateEmployeeProfileInput, ValidatedCreateEmployee,
    ValidatedUpdateEmployee,
};
use crate::platform::account_provisioning::UpdateAccountProfileInput;
use crate::shared::date::parse_flexible_date;
use crate::shared::password::random_password;

const MIN_IDENTIFIER_LEN: usize = 3;
const MAX_IDENTIFIER_LEN: usize = 50;
const MAX_PASSWORD_LEN: usize = 255;
const MAX_NAME_LEN: usize = 100;
const MAX_NIK_LEN: usize = 16;
const MAX_BIRTH_PLACE_LEN: usize = 100;
const MAX_EMAIL_LEN: usize = 255;
const MAX_PHONE_LEN: usize = 15;
const MAX_NIP_LEN: usize = 20;
const MAX_NUPTK_LEN: usize = 20;
const MAX_BY_IDS_COUNT: usize = 500;

fn validate_required(raw: &str, label: &str, max_len: usize) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request(format!("{label} wajib diisi")));
    }
    if trimmed.chars().count() > max_len {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max_len} karakter"
        )));
    }
    Ok(trimmed.to_owned())
}

fn validate_optional(
    raw: Option<String>,
    label: &str,
    max_len: usize,
) -> Result<Option<String>, AppError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > max_len {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max_len} karakter"
        )));
    }
    Ok(Some(trimmed.to_owned()))
}

fn validate_email(raw: Option<String>) -> Result<Option<String>, AppError> {
    let Some(email) = validate_optional(raw, "Email", MAX_EMAIL_LEN)? else {
        return Ok(None);
    };
    let parts: Vec<&str> = email.split('@').collect();
    let valid = !email.chars().any(char::is_whitespace)
        && parts.len() == 2
        && !parts[0].is_empty()
        && !parts[1].is_empty()
        && parts[1].contains('.')
        && !parts[1].starts_with('.')
        && !parts[1].ends_with('.')
        && !parts[1].contains("..");
    if !valid {
        return Err(AppError::bad_request("Format email tidak valid"));
    }
    Ok(Some(email))
}

fn validate_gender(raw: &str) -> Result<String, AppError> {
    match raw.trim() {
        "MALE" => Ok("MALE".to_owned()),
        "FEMALE" => Ok("FEMALE".to_owned()),
        _ => Err(AppError::bad_request(
            "Jenis kelamin harus bernilai MALE atau FEMALE",
        )),
    }
}

fn validate_identifier(raw: String) -> Result<String, AppError> {
    let len = raw.chars().count();
    if !(MIN_IDENTIFIER_LEN..=MAX_IDENTIFIER_LEN).contains(&len) {
        return Err(AppError::bad_request(format!(
            "Identifier harus antara {MIN_IDENTIFIER_LEN} sampai {MAX_IDENTIFIER_LEN} karakter"
        )));
    }
    Ok(raw)
}

fn validate_patch_code(
    field: PatchField<String>,
    label: &str,
    max_len: usize,
) -> Result<PatchField<String>, AppError> {
    let normalized = field.normalize();
    if let PatchField::Set(ref value) = normalized
        && value.chars().count() > max_len
    {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max_len} karakter"
        )));
    }
    Ok(normalized)
}

pub(crate) fn validate_create(
    input: CreateEmployeeInput,
) -> Result<ValidatedCreateEmployee, AppError> {
    let name = validate_required(&input.name, "Nama", MAX_NAME_LEN)?;
    let nik = validate_required(&input.nik, "NIK", MAX_NIK_LEN)?;
    let gender = validate_gender(&input.gender)?;
    let birth_place = validate_required(&input.birth_place, "Tempat lahir", MAX_BIRTH_PLACE_LEN)?;
    let birth_date = parse_flexible_date(&input.birth_date)?;
    let email = validate_email(input.email)?;
    let phone = validate_optional(input.phone, "Telepon", MAX_PHONE_LEN)?;
    let nip = validate_optional(input.nip, "NIP", MAX_NIP_LEN)?;
    let nuptk = validate_optional(input.nuptk, "NUPTK", MAX_NUPTK_LEN)?;
    let fallback = nip
        .clone()
        .or_else(|| nuptk.clone())
        .unwrap_or_else(|| nik.clone());
    let chosen_id = input
        .identifier
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback);
    let identifier = validate_identifier(chosen_id)?;
    let password = validate_optional(input.password, "Password", MAX_PASSWORD_LEN)?
        .unwrap_or_else(random_password);
    Ok(ValidatedCreateEmployee {
        identifier,
        password,
        name,
        nik,
        gender,
        birth_place,
        birth_date,
        email,
        phone,
        nip,
        nuptk,
        employment_type_id: input.employment_type_id,
        position_id: input.position_id,
    })
}

pub(crate) fn validate_update(
    input: UpdateEmployeeInput,
) -> Result<ValidatedUpdateEmployee, AppError> {
    Ok(ValidatedUpdateEmployee {
        nip: validate_patch_code(input.nip, "NIP", MAX_NIP_LEN)?,
        nuptk: validate_patch_code(input.nuptk, "NUPTK", MAX_NUPTK_LEN)?,
        employment_type_id: input.employment_type_id,
    })
}

pub(crate) fn validate_update_profile(
    input: UpdateEmployeeProfileInput,
) -> Result<UpdateAccountProfileInput, AppError> {
    Ok(UpdateAccountProfileInput {
        name: input
            .name
            .as_deref()
            .map(|v| validate_required(v, "Nama", MAX_NAME_LEN))
            .transpose()?,
        nik: input
            .nik
            .as_deref()
            .map(|v| validate_required(v, "NIK", MAX_NIK_LEN))
            .transpose()?,
        gender: input.gender.as_deref().map(validate_gender).transpose()?,
        birth_place: input
            .birth_place
            .as_deref()
            .map(|v| validate_required(v, "Tempat lahir", MAX_BIRTH_PLACE_LEN))
            .transpose()?,
        birth_date: input
            .birth_date
            .as_deref()
            .map(parse_flexible_date)
            .transpose()?,
        email: validate_email(input.email)?,
        phone: validate_optional(input.phone, "Telepon", MAX_PHONE_LEN)?,
    })
}

pub(crate) fn validate_by_ids(ids: &[Uuid]) -> Result<(), AppError> {
    if ids.len() > MAX_BY_IDS_COUNT {
        return Err(AppError::bad_request_code(
            "TOO_MANY_IDS",
            format!("Maksimal {MAX_BY_IDS_COUNT} ID dalam satu permintaan"),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_email_checks_basic_format() {
        assert!(validate_email(Some("a@b.com".to_owned())).is_ok());
        assert!(validate_email(Some("bad-email".to_owned())).is_err());
        assert!(validate_email(Some("   ".to_owned())).is_ok_and(|v| v.is_none()));
    }

    #[test]
    fn validate_by_ids_rejects_over_500() {
        let ids: Vec<Uuid> = (0..501).map(|_| Uuid::new_v4()).collect();
        assert!(validate_by_ids(&ids).is_err());
        assert!(validate_by_ids(&ids[..500]).is_ok());
    }
}
