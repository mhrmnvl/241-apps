use chrono::NaiveDate;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use crate::modules::parents::domain::IncomeRange;
use crate::modules::student_parents::domain::ParentRelation;
use crate::platform::account_provisioning::PersonAddressInput;
use crate::shared::password::random_password;

pub(crate) const MAX_IDENTIFIER_LEN: usize = 50;
pub(crate) const MAX_PASSWORD_LEN: usize = 255;
pub(crate) const MAX_NAME_LEN: usize = 100;
pub(crate) const MAX_NIK_LEN: usize = 16;
pub(crate) const MAX_BIRTH_PLACE_LEN: usize = 100;
pub(crate) const MAX_EMAIL_LEN: usize = 255;
pub(crate) const MAX_PHONE_LEN: usize = 15;
pub(crate) const MAX_NIS_LEN: usize = 20;
pub(crate) const MAX_PREV_SCHOOL_NAME_LEN: usize = 200;
pub(crate) const MAX_PREV_SCHOOL_NPSN_LEN: usize = 20;
pub(crate) const MAX_PREV_SCHOOL_ADDR_LEN: usize = 255;

#[derive(Debug, Clone)]
pub(crate) struct ValidatedParentInput {
    pub name: String,
    pub nik: String,
    pub birth_place: String,
    pub birth_date: NaiveDate,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub occupation_id: Uuid,
    pub education_id: Option<Uuid>,
    pub income: Option<IncomeRange>,
    pub relation: ParentRelation,
    pub is_primary: bool,
}

pub(crate) fn validate_required_text(
    raw: &str,
    max: usize,
    label: &str,
) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if len == 0 || len > max {
        return Err(AppError::bad_request(format!(
            "{label} harus berisi 1 sampai {max} karakter"
        )));
    }
    Ok(trimmed.to_owned())
}

pub(crate) fn validate_optional_text(
    raw: Option<String>,
    max: usize,
    label: &str,
) -> Result<Option<String>, AppError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > max {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max} karakter"
        )));
    }
    Ok(Some(trimmed.to_owned()))
}

pub(crate) fn validate_code_allow_empty(
    raw: Option<String>,
    max: usize,
    label: &str,
) -> Result<String, AppError> {
    let trimmed = raw.unwrap_or_default().trim().to_owned();
    if trimmed.chars().count() > max {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max} karakter"
        )));
    }
    Ok(trimmed)
}

pub(crate) fn validate_patch_text(
    field: PatchField<String>,
    max: usize,
    label: &str,
) -> Result<PatchField<String>, AppError> {
    match field.normalize() {
        PatchField::Unchanged => Ok(PatchField::Unchanged),
        PatchField::Clear => Ok(PatchField::Clear),
        PatchField::Set(value) => {
            if value.chars().count() > max {
                return Err(AppError::bad_request(format!(
                    "{label} maksimal {max} karakter"
                )));
            }
            Ok(PatchField::Set(value))
        }
    }
}

pub(crate) fn validate_optional_range(
    value: Option<i32>,
    min: i32,
    max: i32,
    label: &str,
) -> Result<Option<i32>, AppError> {
    if let Some(num) = value
        && (num < min || num > max)
    {
        return Err(AppError::bad_request(format!(
            "{label} harus di antara {min} dan {max}"
        )));
    }
    Ok(value)
}

pub(crate) fn validate_patch_range(
    field: PatchField<i32>,
    min: i32,
    max: i32,
    label: &str,
) -> Result<PatchField<i32>, AppError> {
    if let PatchField::Set(num) = field
        && (num < min || num > max)
    {
        return Err(AppError::bad_request(format!(
            "{label} harus di antara {min} dan {max}"
        )));
    }
    Ok(field)
}

pub(crate) fn validate_address(
    address: PersonAddressInput,
) -> Result<PersonAddressInput, AppError> {
    Ok(PersonAddressInput {
        street: validate_required_text(&address.street, 255, "Jalan")?,
        rt: validate_required_text(&address.rt, 10, "RT")?,
        rw: validate_required_text(&address.rw, 10, "RW")?,
        village: validate_required_text(&address.village, 100, "Desa/Kelurahan")?,
        district: validate_required_text(&address.district, 100, "Kecamatan")?,
        city: validate_required_text(&address.city, 100, "Kota/Kabupaten")?,
        province: validate_required_text(&address.province, 100, "Provinsi")?,
        country: validate_optional_text(address.country, 100, "Negara")?,
        postal_code: validate_required_text(&address.postal_code, 20, "Kode pos")?,
    })
}

pub(crate) fn resolve_identifier(
    explicit: Option<String>,
    nis: &str,
    name: &str,
) -> Result<String, AppError> {
    if let Some(value) = validate_optional_text(explicit, MAX_IDENTIFIER_LEN, "Identifier")? {
        return Ok(value);
    }
    if !nis.is_empty() {
        return Ok(nis.to_owned());
    }
    let collapsed = name
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(".");
    Ok(collapsed)
}

pub(crate) fn resolve_password(explicit: Option<String>) -> Result<String, AppError> {
    let Some(raw) = explicit else {
        return Ok(random_password());
    };
    if raw.is_empty() {
        return Ok(random_password());
    }
    if raw.chars().count() > MAX_PASSWORD_LEN {
        return Err(AppError::bad_request(format!(
            "Password maksimal {MAX_PASSWORD_LEN} karakter"
        )));
    }
    Ok(raw)
}
