use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub(crate) const MAX_NAME_CHARS: usize = 50;
pub(crate) const DEFAULT_SEQUENCE: i32 = 99;
pub(crate) const MIN_SEQUENCE: i32 = 1;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema, PartialEq, Eq, sqlx::Type)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[sqlx(type_name = "varchar", rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum SemesterTypeCode {
    Odd,
    Even,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SemesterTypeDto {
    pub id: Uuid,
    pub code: SemesterTypeCode,
    pub name: String,
    pub sequence: i32,
    pub is_active: bool,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateSemesterTypeInput {
    pub code: SemesterTypeCode,
    pub name: String,
    pub sequence: Option<i32>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateSemesterTypeInput {
    pub code: Option<SemesterTypeCode>,
    pub name: Option<String>,
    pub sequence: Option<i32>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone)]
pub(crate) struct PagedSemesterTypes {
    pub items: Vec<SemesterTypeDto>,
    pub total: i64,
}

fn validate_name(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "semesterTypeName"));
    }
    if trimmed.chars().count() > MAX_NAME_CHARS {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "semesterTypeName")
            .with("max", MAX_NAME_CHARS));
    }
    Ok(trimmed.to_owned())
}

fn validate_sequence(sequence: i32) -> Result<i32, AppError> {
    if sequence < MIN_SEQUENCE {
        return Err(AppError::bad_request("FIELD_NOT_POSITIVE").with("field", "semesterTypeOrder"));
    }
    Ok(sequence)
}

impl CreateSemesterTypeInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        self.name = validate_name(&self.name)?;
        self.sequence = Some(validate_sequence(
            self.sequence.unwrap_or(DEFAULT_SEQUENCE),
        )?);
        self.is_active = Some(self.is_active.unwrap_or(true));
        Ok(self)
    }
}

impl UpdateSemesterTypeInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        if let Some(raw) = self.name {
            self.name = Some(validate_name(&raw)?);
        }
        self.sequence = self.sequence.map(validate_sequence).transpose()?;
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_name_and_sequence_defaults_and_bounds() -> TestResult {
        let created = CreateSemesterTypeInput {
            code: SemesterTypeCode::Odd,
            name: "  Ganjil  ".to_owned(),
            sequence: None,
            is_active: None,
        }
        .validate()?;
        assert_eq!(created.name, "Ganjil");
        assert_eq!(created.sequence, Some(99));
        assert_eq!(created.is_active, Some(true));

        let bad_seq = CreateSemesterTypeInput {
            code: SemesterTypeCode::Odd,
            name: "Ganjil".to_owned(),
            sequence: Some(0),
            is_active: Some(true),
        };
        assert_eq!(
            bad_seq.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let bad_update = UpdateSemesterTypeInput {
            code: None,
            name: Some("x".repeat(51)),
            sequence: None,
            is_active: None,
        };
        assert_eq!(
            bad_update.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }
}
