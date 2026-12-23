use platform_core::error::{AppError, Refusal};
use platform_core::password_policy::check_password;
use uuid::Uuid;

use crate::modules::students::domain::validation::{
    MAX_BIRTH_PLACE_LEN, MAX_EMAIL_LEN, MAX_NAME_LEN, MAX_NIK_LEN, MAX_NIS_LEN, MAX_PHONE_LEN,
    MAX_USERNAME_LEN, validate_optional_text, validate_required_text,
};
use crate::modules::students::domain::{CreateStudentInput, UserGender};
use crate::modules::students::http::import_export_dto::BulkImportStudentRowDto;
use crate::shared::date::require_date;

const MAX_CLASSROOM_CODE_LEN: usize = 50;

pub(crate) fn validate_import_row(dto: &BulkImportStudentRowDto) -> Vec<Refusal> {
    let mut issues: Vec<Refusal> = [
        validate_required_text(&dto.username, MAX_USERNAME_LEN, "username").err(),
        check_password(&dto.password, Some(dto.username.trim()))
            .err()
            .map(AppError::from),
        validate_required_text(&dto.name, MAX_NAME_LEN, "name").err(),
        validate_required_text(&dto.nik, MAX_NIK_LEN, "nik").err(),
        parse_gender(dto.gender.as_deref()).err(),
        validate_required_text(&dto.birth_place, MAX_BIRTH_PLACE_LEN, "birthPlace").err(),
        validate_required_text(&dto.nis, MAX_NIS_LEN, "nis").err(),
        validate_required_text(&dto.nisn, MAX_NIS_LEN, "nisn").err(),
        validate_optional_email(dto.email.clone()).err(),
        validate_optional_phone(dto.phone.clone()).err(),
        validate_optional_text(
            dto.classroom_code.clone(),
            MAX_CLASSROOM_CODE_LEN,
            "classroomCode",
        )
        .err(),
    ]
    .into_iter()
    .flatten()
    .map(AppError::into_refusal)
    .collect();
    if require_date(&dto.birth_date).is_err() {
        issues.push(Refusal::new("FIELD_INVALID").with("field", "birthDate"));
    }
    issues
}

pub(crate) fn build_create_input(
    data: &BulkImportStudentRowDto,
    grade_id: Option<Uuid>,
    classroom_id: Option<Uuid>,
) -> Result<CreateStudentInput, AppError> {
    let nis = validate_required_text(&data.nis, MAX_NIS_LEN, "nis")?;
    let nisn = validate_required_text(&data.nisn, MAX_NIS_LEN, "nisn")?;
    let password = (!data.password.is_empty()).then(|| data.password.clone());
    let username = non_empty(&data.username);
    Ok(CreateStudentInput {
        username,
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

pub(crate) fn parse_gender(raw: Option<&str>) -> Result<UserGender, AppError> {
    match raw.map(str::trim) {
        Some("MALE") => Ok(UserGender::Male),
        Some("FEMALE") => Ok(UserGender::Female),
        _ => Err(AppError::bad_request("FIELD_INVALID").with("field", "gender")),
    }
}

pub(crate) fn validate_optional_email(raw: Option<String>) -> Result<Option<String>, AppError> {
    let email = validate_optional_text(raw, MAX_EMAIL_LEN, "Email")?;
    if let Some(ref val) = email
        && !is_valid_email(val)
    {
        return Err(AppError::bad_request("FIELD_INVALID").with("field", "email"));
    }
    Ok(email)
}

pub(crate) fn validate_optional_phone(raw: Option<String>) -> Result<Option<String>, AppError> {
    let phone = validate_optional_text(raw, MAX_PHONE_LEN, "phone")?;
    if let Some(ref val) = phone
        && !is_valid_phone(val)
    {
        return Err(AppError::bad_request("FIELD_INVALID").with("field", "phone"));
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
