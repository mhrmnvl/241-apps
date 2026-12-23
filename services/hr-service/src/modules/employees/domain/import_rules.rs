use platform_core::error::{AppError, Refusal};
use platform_core::password_policy::check_password;

use super::import_models::{BulkImportEmployeeRowDto, ResolveBulkImportConflictsDto};
use super::models::EmployeeDto;
use super::validation::{
    MAX_NAME_LEN, MAX_NIK_LEN, MAX_NIP_LEN, MAX_NUPTK_LEN, MAX_PHONE_LEN, MAX_PLACE_LEN,
    validate_email, validate_gender, validate_optional, validate_required, validate_username,
};
use crate::shared::date::require_date;
use crate::shared::excel::parser::MAX_IMPORT_ROWS;
use crate::shared::excel::writer::EmployeeExportRow;

pub(crate) fn normalize_optional(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn is_valid_phone(phone: &str) -> bool {
    phone.chars().all(|ch| ch.is_ascii_digit() || ch == '+')
}

pub(crate) fn validate_import_row(row: &BulkImportEmployeeRowDto) -> Vec<Refusal> {
    let mut issues: Vec<Refusal> = [
        validate_username(row.username.trim().to_owned()).err(),
        check_password(&row.password, Some(row.username.trim()))
            .err()
            .map(AppError::from),
        validate_required(&row.name, "name", MAX_NAME_LEN).err(),
        validate_required(&row.nik, "nik", MAX_NIK_LEN).err(),
        validate_gender(&row.gender).err(),
        validate_required(&row.birth_place, "birthPlace", MAX_PLACE_LEN).err(),
        validate_email(row.email.clone()).err(),
        validate_optional(row.phone.clone(), "phone", MAX_PHONE_LEN).err(),
        validate_optional(row.nip.clone(), "nip", MAX_NIP_LEN).err(),
        validate_optional(row.nuptk.clone(), "nuptk", MAX_NUPTK_LEN).err(),
    ]
    .into_iter()
    .flatten()
    .map(AppError::into_refusal)
    .collect();
    if require_date(&row.birth_date).is_err() {
        issues.push(Refusal::new("FIELD_INVALID").with("field", "birthDate"));
    }
    if normalize_optional(row.phone.as_deref()).is_some_and(|phone| !is_valid_phone(&phone)) {
        issues.push(Refusal::new("FIELD_INVALID").with("field", "phone"));
    }
    if row.employment_type_code.trim().is_empty() {
        issues.push(Refusal::new("FIELD_REQUIRED").with("field", "employmentTypeCode"));
    }
    issues
}

pub(crate) fn validate_resolve_request(
    input: &ResolveBulkImportConflictsDto,
) -> Result<(), AppError> {
    if input.conflicts.len() > MAX_IMPORT_ROWS {
        return Err(AppError::bad_request("TOO_MANY_ROWS").with("max", MAX_IMPORT_ROWS));
    }
    for (idx, item) in input.conflicts.iter().enumerate() {
        let issues = validate_import_row(&item.data);
        if !issues.is_empty() {
            return Err(AppError::bad_request("INVALID_IMPORT_ROW")
                .with("row", idx + 1)
                .with("issues", issues));
        }
    }
    Ok(())
}

pub(crate) fn to_export_row(dto: &EmployeeDto) -> EmployeeExportRow {
    let profile = dto.user.as_ref().and_then(|u| u.profile.as_ref());
    let personal = dto.personal.as_ref();
    let primary_position = dto.positions.first().map(|p| p.position.name.clone());
    EmployeeExportRow {
        name: profile.map_or_else(String::new, |p| p.name.clone()),
        nik: personal.map_or_else(String::new, |p| p.nik.clone()),
        nip: dto.nip.clone(),
        nuptk: dto.nuptk.clone(),
        employment_type_name: dto.employment_type.name.clone(),
        gender: profile.map(|p| p.gender.clone()),
        birth_place: personal.map_or_else(String::new, |p| p.birth_place.clone()),
        birth_date: personal.map(|p| p.birth_date),
        email: personal.and_then(|p| p.email.clone()),
        phone: personal.and_then(|p| p.phone.clone()),
        primary_position,
        username: dto
            .user
            .as_ref()
            .map_or_else(String::new, |u| u.username.clone()),
        is_active: dto.user.as_ref().is_some_and(|u| u.is_active),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_row() -> BulkImportEmployeeRowDto {
        BulkImportEmployeeRowDto {
            username: "emp001".to_owned(),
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
        assert_eq!(validate_import_row(&valid_row()), Vec::new());

        let mut bad = valid_row();
        bad.username = "ab".to_owned();
        bad.password = "short".to_owned();
        bad.gender = "OTHER".to_owned();
        bad.birth_date = "2025-02-30".to_owned();
        bad.email = Some("bad-email".to_owned());
        bad.phone = Some("0812-345".to_owned());
        bad.employment_type_code = "  ".to_owned();
        let mut fields: Vec<String> = validate_import_row(&bad)
            .into_iter()
            .map(|issue| issue.data["field"].as_str().unwrap_or_default().to_owned())
            .collect();
        fields.sort();
        assert_eq!(
            fields,
            [
                "birthDate",
                "email",
                "employmentTypeCode",
                "gender",
                "password",
                "phone",
                "username"
            ]
        );
    }
}
