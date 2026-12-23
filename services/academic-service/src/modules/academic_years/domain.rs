use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub(crate) const MAX_NAME_CHARS: usize = 50;
pub(crate) const MIN_START_YEAR: i32 = 1900;
pub(crate) const MAX_START_YEAR: i32 = 2999;
pub(crate) const MAX_BY_IDS: usize = 200;

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AcademicYearDto {
    pub id: Uuid,
    pub name: String,
    pub start_year: i32,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AcademicYearSummaryDto {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateAcademicYearInput {
    pub name: String,
    pub start_year: i32,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct UpdateAcademicYearInput {
    pub name: Option<String>,
    pub start_year: Option<i32>,
}

#[derive(Debug, Clone)]
pub(crate) struct PagedAcademicYears {
    pub items: Vec<AcademicYearDto>,
    pub total: i64,
}

fn validate_name(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "academicYearName"));
    }
    if trimmed.chars().count() > MAX_NAME_CHARS {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "academicYearName")
            .with("max", MAX_NAME_CHARS));
    }
    Ok(trimmed.to_owned())
}

fn validate_start_year(year: i32) -> Result<i32, AppError> {
    if !(MIN_START_YEAR..=MAX_START_YEAR).contains(&year) {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "startYear")
            .with("min", MIN_START_YEAR)
            .with("max", MAX_START_YEAR));
    }
    Ok(year)
}

pub(crate) fn validate_ids_batch(ids: &[Uuid]) -> Result<Vec<Uuid>, AppError> {
    if ids.len() > MAX_BY_IDS {
        return Err(AppError::bad_request("TOO_MANY_IDS").with("max", MAX_BY_IDS));
    }
    let mut unique = Vec::with_capacity(ids.len());
    for &id in ids {
        if !unique.contains(&id) {
            unique.push(id);
        }
    }
    Ok(unique)
}

impl CreateAcademicYearInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        self.name = validate_name(&self.name)?;
        self.start_year = validate_start_year(self.start_year)?;
        self.is_active = Some(self.is_active.unwrap_or(false));
        Ok(self)
    }
}

impl UpdateAcademicYearInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        if let Some(raw) = self.name {
            self.name = Some(validate_name(&raw)?);
        }
        self.start_year = self.start_year.map(validate_start_year).transpose()?;
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn create_and_update_validate_name_and_year_bounds() -> TestResult {
        let created = CreateAcademicYearInput {
            name: "  2025/2026  ".to_owned(),
            start_year: 2025,
            is_active: None,
        }
        .validate()?;
        assert_eq!(created.name, "2025/2026");
        assert_eq!(created.is_active, Some(false));

        let bad_year = CreateAcademicYearInput {
            name: "1899/1900".to_owned(),
            start_year: 1899,
            is_active: Some(false),
        };
        assert_eq!(
            bad_year.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let too_long = UpdateAcademicYearInput {
            name: Some("x".repeat(51)),
            start_year: None,
        };
        assert_eq!(
            too_long.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let rejected: Result<UpdateAcademicYearInput, _> =
            serde_json::from_str(r#"{"isActive":true}"#);
        assert!(rejected.is_err());

        let too_many: Vec<Uuid> = (0..201).map(|_| Uuid::new_v4()).collect();
        assert_eq!(
            validate_ids_batch(&too_many).err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }
}
