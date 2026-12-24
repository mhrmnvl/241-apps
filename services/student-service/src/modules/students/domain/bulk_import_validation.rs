use platform_core::error::{AppError, Refusal};
use platform_core::fields::{parse_nik, parse_nisn};
use platform_core::password_policy::check_password;
use uuid::Uuid;

use crate::modules::students::domain::validation::{
    MAX_BIRTH_PLACE_LEN, MAX_NAME_LEN, MAX_NIS_LEN, MAX_USERNAME_LEN, validate_email,
    validate_optional_text, validate_phone, validate_required_text,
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
        parse_nik(&dto.nik).map_err(|e| e.at("nik")).err(),
        parse_gender(dto.gender.as_deref()).err(),
        validate_required_text(&dto.birth_place, MAX_BIRTH_PLACE_LEN, "birthPlace").err(),
        validate_required_text(&dto.nis, MAX_NIS_LEN, "nis").err(),
        parse_nisn(&dto.nisn).map_err(|e| e.at("nisn")).err(),
        validate_email(dto.email.as_deref(), "email").err(),
        validate_phone(dto.phone.as_deref(), "phone").err(),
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
    let nisn = parse_nisn(&data.nisn).map_err(|e| e.at("nisn"))?;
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
        email: validate_email(data.email.as_deref(), "email")?,
        phone: validate_phone(data.phone.as_deref(), "phone")?,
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

fn non_empty(raw: &str) -> Option<String> {
    (!raw.trim().is_empty()).then(|| raw.to_owned())
}
