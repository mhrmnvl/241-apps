use platform_core::error::AppError;

use super::import_models::{BulkImportEmployeeRowDto, ResolveBulkImportConflictsDto};
use super::models::EmployeeDto;
use crate::shared::date::parse_flexible_date;
use crate::shared::excel::parser::MAX_IMPORT_ROWS;
use crate::shared::excel::writer::EmployeeExportRow;

const MIN_IDENTIFIER_LEN: usize = 3;
const MAX_IDENTIFIER_LEN: usize = 50;
const MIN_PASSWORD_LEN: usize = 8;
const MAX_PASSWORD_LEN: usize = 255;
const MAX_NAME_LEN: usize = 100;
const MAX_NIK_LEN: usize = 16;
const MAX_PLACE_LEN: usize = 100;
const MAX_EMAIL_LEN: usize = 255;
const MAX_PHONE_LEN: usize = 15;
const MAX_NIP_LEN: usize = 20;
const MAX_NUPTK_LEN: usize = 20;

pub(crate) fn normalize_optional(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn check_required(raw: &str, label: &str, max_len: usize, errors: &mut Vec<String>) {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        errors.push(format!("{label} must not be empty"));
    } else if trimmed.chars().count() > max_len {
        errors.push(format!("{label} must be at most {max_len} characters"));
    }
}

fn check_optional_len(raw: Option<&str>, label: &str, max_len: usize, errors: &mut Vec<String>) {
    if let Some(value) = normalize_optional(raw)
        && value.chars().count() > max_len
    {
        errors.push(format!("{label} must be at most {max_len} characters"));
    }
}

fn is_valid_email(email: &str) -> bool {
    let parts: Vec<&str> = email.split('@').collect();
    !email.chars().any(char::is_whitespace)
        && parts.len() == 2
        && !parts[0].is_empty()
        && !parts[1].is_empty()
        && parts[1].contains('.')
        && !parts[1].starts_with('.')
        && !parts[1].ends_with('.')
        && !parts[1].contains("..")
}

fn is_valid_phone(phone: &str) -> bool {
    phone.chars().all(|ch| ch.is_ascii_digit() || ch == '+')
}

fn check_identifier(raw: &str, errors: &mut Vec<String>) {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if trimmed.is_empty() {
        errors.push("identifier must not be empty".to_owned());
    } else if !(MIN_IDENTIFIER_LEN..=MAX_IDENTIFIER_LEN).contains(&len) {
        errors.push(format!(
            "identifier must be between {MIN_IDENTIFIER_LEN} and {MAX_IDENTIFIER_LEN} characters"
        ));
    }
}

fn check_password(password: &str, errors: &mut Vec<String>) {
    let len = password.chars().count();
    if password.trim().is_empty() {
        errors.push("password must not be empty".to_owned());
    } else if !(MIN_PASSWORD_LEN..=MAX_PASSWORD_LEN).contains(&len) {
        errors.push(format!(
            "password must be between {MIN_PASSWORD_LEN} and {MAX_PASSWORD_LEN} characters"
        ));
    }
}

fn check_optional_fields(row: &BulkImportEmployeeRowDto, errors: &mut Vec<String>) {
    if let Some(email) = normalize_optional(row.email.as_deref()) {
        if email.chars().count() > MAX_EMAIL_LEN {
            errors.push(format!("email must be at most {MAX_EMAIL_LEN} characters"));
        } else if !is_valid_email(&email) {
            errors.push("email must be a valid email address".to_owned());
        }
    }
    if let Some(phone) = normalize_optional(row.phone.as_deref()) {
        if phone.chars().count() > MAX_PHONE_LEN {
            errors.push(format!("phone must be at most {MAX_PHONE_LEN} characters"));
        }
        if !is_valid_phone(&phone) {
            errors.push("phone must contain only numbers or +".to_owned());
        }
    }
    check_optional_len(row.nip.as_deref(), "nip", MAX_NIP_LEN, errors);
    check_optional_len(row.nuptk.as_deref(), "nuptk", MAX_NUPTK_LEN, errors);
}

pub(crate) fn validate_import_row(row: &BulkImportEmployeeRowDto) -> Vec<String> {
    let mut errors = Vec::new();
    check_identifier(&row.identifier, &mut errors);
    check_password(&row.password, &mut errors);
    check_required(&row.name, "name", MAX_NAME_LEN, &mut errors);
    check_required(&row.nik, "nik", MAX_NIK_LEN, &mut errors);
    if !matches!(row.gender.trim(), "MALE" | "FEMALE") {
        errors.push("gender must be MALE or FEMALE".to_owned());
    }
    check_required(&row.birth_place, "birthPlace", MAX_PLACE_LEN, &mut errors);
    if parse_flexible_date(&row.birth_date).is_err() {
        errors.push("birthDate must be a valid date".to_owned());
    }
    if row.employment_type_code.trim().is_empty() {
        errors.push("employmentTypeCode must not be empty".to_owned());
    }
    check_optional_fields(row, &mut errors);
    errors
}

pub(crate) fn validate_resolve_request(
    input: &ResolveBulkImportConflictsDto,
) -> Result<(), AppError> {
    if input.conflicts.len() > MAX_IMPORT_ROWS {
        return Err(AppError::bad_request_code(
            "TOO_MANY_CONFLICTS",
            format!("Maksimal {MAX_IMPORT_ROWS} item dalam satu permintaan"),
        ));
    }
    for (idx, item) in input.conflicts.iter().enumerate() {
        let errs = validate_import_row(&item.data);
        if !errs.is_empty() {
            return Err(AppError::bad_request(format!(
                "Invalid conflict data at index {idx}: {}",
                errs.join("; ")
            )));
        }
    }
    Ok(())
}

pub(crate) fn to_export_row(dto: &EmployeeDto) -> EmployeeExportRow {
    let profile = dto.user.as_ref().and_then(|u| u.profile.as_ref());
    let primary_position = dto.positions.first().map(|p| p.position.name.clone());
    EmployeeExportRow {
        name: profile.map_or_else(String::new, |p| p.name.clone()),
        nik: profile.map_or_else(String::new, |p| p.nik.clone()),
        nip: dto.nip.clone(),
        nuptk: dto.nuptk.clone(),
        employment_type_name: dto.employment_type.name.clone(),
        gender: profile.map(|p| p.gender.clone()),
        birth_place: profile.map_or_else(String::new, |p| p.birth_place.clone()),
        birth_date: profile.map(|p| p.birth_date),
        email: profile.and_then(|p| p.email.clone()),
        phone: profile.and_then(|p| p.phone.clone()),
        primary_position,
        identifier: dto
            .user
            .as_ref()
            .map_or_else(String::new, |u| u.identifier.clone()),
        is_active: dto.user.as_ref().is_some_and(|u| u.is_active),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_row() -> BulkImportEmployeeRowDto {
        BulkImportEmployeeRowDto {
            identifier: "emp001".to_owned(),
            password: "Password123!".to_owned(),
            name: "Budi".to_owned(),
            nik: "3205010101900001".to_owned(),
            gender: "MALE".to_owned(),
            birth_place: "Garut".to_owned(),
            birth_date: "1990-01-01".to_owned(),
            email: Some("budi@mts241.sch.id".to_owned()),
            phone: Some("+628123456789".to_owned()),
            nip: Some("19900101".to_owned()),
            nuptk: None,
            employment_type_code: "PNS".to_owned(),
        }
    }

    #[test]
    fn validate_import_row_accepts_valid_and_rejects_bad_fields() {
        assert_eq!(validate_import_row(&valid_row()), Vec::<String>::new());

        let mut bad = valid_row();
        bad.identifier = "ab".to_owned();
        bad.password = "short".to_owned();
        bad.gender = "OTHER".to_owned();
        bad.birth_date = "2025-02-30".to_owned();
        bad.email = Some("bad-email".to_owned());
        bad.phone = Some("0812-345".to_owned());
        bad.employment_type_code = "  ".to_owned();
        let errs = validate_import_row(&bad);
        assert_eq!(errs.len(), 7);
    }
}
