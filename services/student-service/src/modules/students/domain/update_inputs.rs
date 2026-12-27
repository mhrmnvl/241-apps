use jiff::civil::Date;
use serde::Deserialize;
use service_kit::error::AppError;
use service_kit::fields::{parse_changed, parse_nisn, parse_npsn, parse_patch};
use service_kit::pagination::SortOrder;
use service_kit::patch::PatchField;
use utoipa::ToSchema;
use uuid::Uuid;

use super::enums::{FamilyStatus, StudentStatus};
use super::sort::StudentSortKey;
use super::validation::{
    MAX_NIS_LEN, MAX_PREV_SCHOOL_ADDR_LEN, MAX_PREV_SCHOOL_NAME_LEN, validate_patch_range,
    validate_patch_text,
};
use crate::shared::date::require_date;

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateStudentInput {
    #[serde(default)]
    pub nis: Option<String>,
    #[serde(default)]
    pub nisn: Option<String>,
    #[serde(default)]
    pub status: Option<StudentStatus>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub grade_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<i32>)]
    pub child_order: PatchField<i32>,
    #[serde(default)]
    #[schema(value_type = Option<i32>)]
    pub sibling_count: PatchField<i32>,
    #[serde(default)]
    #[schema(value_type = Option<FamilyStatus>)]
    pub family_status: PatchField<FamilyStatus>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub previous_school_name: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub previous_school_npsn: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub previous_school_address: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub admitted_at: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub admitted_grade_id: PatchField<Uuid>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedUpdateStudent {
    pub nis: Option<String>,
    pub nisn: Option<String>,
    pub status: Option<StudentStatus>,
    pub grade_id: PatchField<Uuid>,
    pub child_order: PatchField<i32>,
    pub sibling_count: PatchField<i32>,
    pub family_status: PatchField<FamilyStatus>,
    pub previous_school_name: PatchField<String>,
    pub previous_school_npsn: PatchField<String>,
    pub previous_school_address: PatchField<String>,
    pub admitted_at: PatchField<Date>,
    pub admitted_grade_id: PatchField<Uuid>,
}

#[derive(Debug, Clone)]
pub(crate) struct StoredCodes {
    pub nisn: String,
    pub previous_school_npsn: Option<String>,
}

impl UpdateStudentInput {
    pub(crate) fn validate(self, stored: &StoredCodes) -> Result<ValidatedUpdateStudent, AppError> {
        let nis = validate_optional_code(self.nis, MAX_NIS_LEN, "nis")?;
        let nisn = self
            .nisn
            .map(|raw| match raw.trim() {
                "" => Ok(String::new()),
                changed => parse_changed(changed, Some(&stored.nisn), parse_nisn),
            })
            .transpose()
            .map_err(|e| e.at("nisn"))?;
        let admitted_at = match self.admitted_at.normalize() {
            PatchField::Unchanged => PatchField::Unchanged,
            PatchField::Clear => PatchField::Clear,
            PatchField::Set(raw) => PatchField::Set(require_date(&raw)?),
        };
        Ok(ValidatedUpdateStudent {
            nis,
            nisn,
            status: self.status,
            grade_id: self.grade_id,
            child_order: validate_patch_range(self.child_order, 1, 30, "childOrder")?,
            sibling_count: validate_patch_range(self.sibling_count, 0, 30, "siblingCount")?,
            family_status: self.family_status,
            previous_school_name: validate_patch_text(
                self.previous_school_name,
                MAX_PREV_SCHOOL_NAME_LEN,
                "previousSchoolName",
            )?,
            previous_school_npsn: parse_patch(
                self.previous_school_npsn,
                stored.previous_school_npsn.as_deref(),
                parse_npsn,
            )
            .map_err(|e| e.at("previousSchoolNpsn"))?,
            previous_school_address: validate_patch_text(
                self.previous_school_address,
                MAX_PREV_SCHOOL_ADDR_LEN,
                "previousSchoolAddress",
            )?,
            admitted_at,
            admitted_grade_id: self.admitted_grade_id,
        })
    }
}

fn validate_optional_code(
    raw: Option<String>,
    max: usize,
    label: &str,
) -> Result<Option<String>, AppError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.chars().count() > max {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", label)
            .with("max", max));
    }
    Ok(Some(trimmed.to_owned()))
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentNisInput {
    pub student_id: Uuid,
    pub nis: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SaveNisRequest {
    pub students: Vec<StudentNisInput>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct ListStudentsFilter {
    pub search: Option<String>,
    pub semester_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub grade_id: Option<Uuid>,
    pub status: Option<StudentStatus>,
    pub is_active: Option<bool>,
    pub sort_by: Option<StudentSortKey>,
    pub sort_order: SortOrder,
}
