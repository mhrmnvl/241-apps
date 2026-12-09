use chrono::NaiveDate;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::time_format::parse_flexible_date;

pub(crate) const MAX_BY_IDS: usize = 500;

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SemesterAcademicYearRefDto {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SemesterTypeRefDto {
    pub id: Uuid,
    pub name: String,
    pub sequence: i32,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SemesterCountDto {
    pub enrollments: i64,
    pub teaching_assignments: i64,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SemesterDto {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub type_id: Uuid,
    #[serde(rename = "type")]
    pub semester_type: SemesterTypeRefDto,
    pub is_active: bool,
    pub academic_year: SemesterAcademicYearRefDto,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    #[serde(rename = "_count", skip_serializing_if = "Option::is_none")]
    pub count: Option<SemesterCountDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SemesterContextDto {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub academic_year_name: String,
    pub type_id: Uuid,
    pub type_name: String,
    pub is_active: bool,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub sequence: i32,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SemesterSummaryDto {
    pub id: Uuid,
    pub type_name: String,
    pub academic_year_name: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateSemesterInput {
    pub academic_year_id: Uuid,
    pub type_id: Uuid,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedCreateSemester {
    pub academic_year_id: Uuid,
    pub type_id: Uuid,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub is_active: bool,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct UpdateSemesterInput {
    pub academic_year_id: Option<Uuid>,
    pub type_id: Option<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub start_date: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub end_date: PatchField<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedUpdateSemester {
    pub academic_year_id: Option<Uuid>,
    pub type_id: Option<Uuid>,
    pub start_date: PatchField<NaiveDate>,
    pub end_date: PatchField<NaiveDate>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct SemesterListFilter<'a> {
    pub search: Option<&'a str>,
    pub academic_year_id: Option<Uuid>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone)]
pub(crate) struct PagedSemesters {
    pub items: Vec<SemesterDto>,
    pub total: i64,
}

pub(crate) fn validate_date_range(
    start_date: Option<NaiveDate>,
    end_date: Option<NaiveDate>,
) -> Result<(), AppError> {
    if let (Some(start), Some(end)) = (start_date, end_date)
        && end <= start
    {
        return Err(AppError::bad_request(
            "Tanggal selesai semester harus setelah tanggal mulai",
        ));
    }
    Ok(())
}

pub(crate) fn merge_patch_date(
    current: Option<NaiveDate>,
    patch: &PatchField<NaiveDate>,
) -> Option<NaiveDate> {
    match patch {
        PatchField::Unchanged => current,
        PatchField::Clear => None,
        PatchField::Set(date) => Some(*date),
    }
}

fn parse_patch_date(field: PatchField<String>) -> Result<PatchField<NaiveDate>, AppError> {
    match field {
        PatchField::Unchanged => Ok(PatchField::Unchanged),
        PatchField::Clear => Ok(PatchField::Clear),
        PatchField::Set(raw) => Ok(PatchField::Set(parse_flexible_date(&raw)?)),
    }
}

pub(crate) fn validate_ids_batch(ids: &[Uuid]) -> Result<Vec<Uuid>, AppError> {
    if ids.len() > MAX_BY_IDS {
        return Err(AppError::bad_request(format!(
            "Maksimal {MAX_BY_IDS} ID semester per permintaan"
        )));
    }
    let mut unique = Vec::with_capacity(ids.len());
    for &id in ids {
        if !unique.contains(&id) {
            unique.push(id);
        }
    }
    Ok(unique)
}

impl CreateSemesterInput {
    pub(crate) fn validate(self) -> Result<ValidatedCreateSemester, AppError> {
        let start_date = self
            .start_date
            .as_deref()
            .map(parse_flexible_date)
            .transpose()?;
        let end_date = self
            .end_date
            .as_deref()
            .map(parse_flexible_date)
            .transpose()?;
        validate_date_range(start_date, end_date)?;
        Ok(ValidatedCreateSemester {
            academic_year_id: self.academic_year_id,
            type_id: self.type_id,
            start_date,
            end_date,
            is_active: self.is_active.unwrap_or(false),
        })
    }
}

impl UpdateSemesterInput {
    pub(crate) fn validate(self) -> Result<ValidatedUpdateSemester, AppError> {
        Ok(ValidatedUpdateSemester {
            academic_year_id: self.academic_year_id,
            type_id: self.type_id,
            start_date: parse_patch_date(self.start_date)?,
            end_date: parse_patch_date(self.end_date)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_semester_dates_patch_fields_and_batch_limit() -> TestResult {
        let created = CreateSemesterInput {
            academic_year_id: Uuid::new_v4(),
            type_id: Uuid::new_v4(),
            start_date: Some("2025-07-14T00:00:00Z".to_owned()),
            end_date: Some("2025-12-20".to_owned()),
            is_active: None,
        }
        .validate()?;
        assert_eq!(created.start_date, NaiveDate::from_ymd_opt(2025, 7, 14));
        assert_eq!(created.end_date, NaiveDate::from_ymd_opt(2025, 12, 20));
        assert!(!created.is_active);

        let equal_dates = CreateSemesterInput {
            academic_year_id: Uuid::new_v4(),
            type_id: Uuid::new_v4(),
            start_date: Some("2025-07-14".to_owned()),
            end_date: Some("2025-07-14".to_owned()),
            is_active: Some(false),
        };
        assert_eq!(
            equal_dates.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let cleared: UpdateSemesterInput = serde_json::from_str(r#"{"startDate":null}"#)?;
        let validated = cleared.validate()?;
        assert_eq!(validated.start_date, PatchField::Clear);
        assert_eq!(validated.end_date, PatchField::Unchanged);
        assert_eq!(
            merge_patch_date(NaiveDate::from_ymd_opt(2025, 7, 14), &validated.start_date),
            None
        );

        let unknown: Result<UpdateSemesterInput, _> = serde_json::from_str(r#"{"isActive":true}"#);
        assert!(unknown.is_err());

        let too_many: Vec<Uuid> = (0..501).map(|_| Uuid::new_v4()).collect();
        assert_eq!(
            validate_ids_batch(&too_many).err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }
}
