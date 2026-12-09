use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::students::domain::validation::{
    MAX_BIRTH_PLACE_LEN, MAX_EMAIL_LEN, MAX_IDENTIFIER_LEN, MAX_NAME_LEN, MAX_NIK_LEN, MAX_NIS_LEN,
    MAX_PASSWORD_LEN, MAX_PHONE_LEN, validate_optional_text, validate_required_text,
};
use crate::modules::students::domain::{CreateStudentInput, UserGender};
use crate::modules::students::http::import_export_dto::BulkImportStudentRowDto;
use crate::shared::date::parse_flexible_date;

const MIN_PASSWORD_LEN: usize = 8;
const MAX_CLASSROOM_CODE_LEN: usize = 50;

pub(crate) fn validate_import_row(dto: &BulkImportStudentRowDto) -> Vec<String> {
    let mut errors = Vec::new();
    check_text_len(
        &dto.identifier,
        1,
        MAX_IDENTIFIER_LEN,
        "identifier",
        &mut errors,
    );
    check_raw_len(
        &dto.password,
        MIN_PASSWORD_LEN,
        MAX_PASSWORD_LEN,
        "password",
        &mut errors,
    );
    check_text_len(&dto.name, 1, MAX_NAME_LEN, "name", &mut errors);
    check_text_len(&dto.nik, 1, MAX_NIK_LEN, "nik", &mut errors);
    if !matches!(dto.gender.as_deref(), Some("MALE" | "FEMALE")) {
        errors.push("gender must be MALE or FEMALE".to_owned());
    }
    check_text_len(
        &dto.birth_place,
        1,
        MAX_BIRTH_PLACE_LEN,
        "birthPlace",
        &mut errors,
    );
    if parse_flexible_date(&dto.birth_date).is_err() {
        errors.push("birthDate must be a valid date".to_owned());
    }
    check_text_len(&dto.nis, 1, MAX_NIS_LEN, "nis", &mut errors);
    check_text_len(&dto.nisn, 1, MAX_NIS_LEN, "nisn", &mut errors);
    validate_optional_fields(dto, &mut errors);
    errors
}

pub(crate) fn build_create_input(
    data: &BulkImportStudentRowDto,
    grade_id: Option<Uuid>,
    classroom_id: Option<Uuid>,
) -> Result<CreateStudentInput, AppError> {
    let nis = validate_required_text(&data.nis, MAX_NIS_LEN, "NIS")?;
    let nisn = validate_required_text(&data.nisn, MAX_NIS_LEN, "NISN")?;
    let password = validate_resolve_password(&data.password)?;
    let identifier = non_empty(&data.identifier);
    Ok(CreateStudentInput {
        identifier,
        password,
        name: data.name.clone(),
        nik: data.nik.clone(),
        gender: parse_gender(data.gender.as_deref())?,
        birth_place: data.birth_place.clone(),
        birth_date: data.birth_date.clone(),
        email: validate_optional_email(data.email.clone())?,
        phone: validate_optional_phone(data.phone.clone())?,
        grade_id,
        classroom_id,
        nis: Some(nis),
        nisn: Some(nisn),
    })
}

fn validate_optional_fields(dto: &BulkImportStudentRowDto, errors: &mut Vec<String>) {
    if let Some(email) = dto
        .email
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        && (email.chars().count() > MAX_EMAIL_LEN || !is_valid_email(email))
    {
        errors.push("email must be a valid email address".to_owned());
    }
    if let Some(phone) = dto
        .phone
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        && (phone.chars().count() > MAX_PHONE_LEN || !is_valid_phone(phone))
    {
        errors.push("phone must contain only numbers or + and be at most 15 chars".to_owned());
    }
    if let Some(code) = dto.classroom_code.as_deref().map(str::trim)
        && code.chars().count() > MAX_CLASSROOM_CODE_LEN
    {
        errors.push(format!(
            "classroomCode must be at most {MAX_CLASSROOM_CODE_LEN} chars"
        ));
    }
}

fn check_text_len(value: &str, min: usize, max: usize, field: &str, errors: &mut Vec<String>) {
    let len = value.trim().chars().count();
    if len < min || len > max {
        errors.push(format!("{field} must be between {min} and {max} chars"));
    }
}

fn check_raw_len(value: &str, min: usize, max: usize, field: &str, errors: &mut Vec<String>) {
    let len = value.chars().count();
    if len < min || len > max {
        errors.push(format!("{field} must be between {min} and {max} chars"));
    }
}

fn validate_resolve_password(raw: &str) -> Result<Option<String>, AppError> {
    if raw.is_empty() {
        return Ok(None);
    }
    let len = raw.chars().count();
    if !(MIN_PASSWORD_LEN..=MAX_PASSWORD_LEN).contains(&len) {
        return Err(AppError::bad_request(format!(
            "Password harus berisi {MIN_PASSWORD_LEN} sampai {MAX_PASSWORD_LEN} karakter"
        )));
    }
    Ok(Some(raw.to_owned()))
}

pub(crate) fn parse_gender(raw: Option<&str>) -> Result<UserGender, AppError> {
    match raw.map(str::trim) {
        Some("MALE") => Ok(UserGender::Male),
        Some("FEMALE") => Ok(UserGender::Female),
        _ => Err(AppError::bad_request("Jenis kelamin tidak valid")),
    }
}

pub(crate) fn validate_optional_email(raw: Option<String>) -> Result<Option<String>, AppError> {
    let email = validate_optional_text(raw, MAX_EMAIL_LEN, "Email")?;
    if let Some(ref val) = email
        && !is_valid_email(val)
    {
        return Err(AppError::bad_request("Format email tidak valid"));
    }
    Ok(email)
}

pub(crate) fn validate_optional_phone(raw: Option<String>) -> Result<Option<String>, AppError> {
    let phone = validate_optional_text(raw, MAX_PHONE_LEN, "Nomor telepon")?;
    if let Some(ref val) = phone
        && !is_valid_phone(val)
    {
        return Err(AppError::bad_request("Format nomor telepon tidak valid"));
    }
    Ok(phone)
}

fn non_empty(raw: &str) -> Option<String> {
    (!raw.trim().is_empty()).then(|| raw.to_owned())
}

fn is_valid_email(value: &str) -> bool {
    if value.chars().any(char::is_whitespace) {
        return false;
    }
    let Some((local, domain)) = value.split_once('@') else {
        return false;
    };
    if local.is_empty()
        || domain.is_empty()
        || domain.contains('@')
        || local.starts_with('.')
        || local.ends_with('.')
        || local.contains("..")
    {
        return false;
    }
    let labels: Vec<&str> = domain.split('.').collect();
    labels.len() >= 2
        && labels.iter().all(|label| {
            !label.is_empty()
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
        && labels
            .last()
            .is_some_and(|tld| tld.len() >= 2 && tld.bytes().all(|b| b.is_ascii_alphabetic()))
}

fn is_valid_phone(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit() || b == b'+')
}
