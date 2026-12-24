use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub(crate) const MAX_NAME_CHARS: usize = 50;

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CalendarTypeDto {
    pub id: Uuid,
    pub name: String,
    pub is_holiday: bool,
    pub is_active: bool,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateCalendarTypeInput {
    pub name: String,
    pub is_holiday: Option<bool>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateCalendarTypeInput {
    pub name: Option<String>,
    pub is_holiday: Option<bool>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone)]
pub(crate) struct PagedCalendarTypes {
    pub items: Vec<CalendarTypeDto>,
    pub total: i64,
}

fn validate_name(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "calendarTypeName"));
    }
    if trimmed.chars().count() > MAX_NAME_CHARS {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "calendarTypeName")
            .with("max", MAX_NAME_CHARS));
    }
    Ok(trimmed.to_owned())
}

impl CreateCalendarTypeInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        self.name = validate_name(&self.name)?;
        self.is_active = Some(self.is_active.unwrap_or(true));
        Ok(self)
    }
}

impl UpdateCalendarTypeInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        if let Some(raw) = self.name {
            self.name = Some(validate_name(&raw)?);
        }
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_name_trim_non_empty_and_max_len() -> TestResult {
        let created = CreateCalendarTypeInput {
            name: "  Libur Nasional  ".to_owned(),
            is_holiday: None,
            is_active: None,
        }
        .validate()?;
        assert_eq!(created.name, "Libur Nasional");
        assert_eq!(created.is_active, Some(true));

        let blank = CreateCalendarTypeInput {
            name: "   ".to_owned(),
            is_holiday: None,
            is_active: Some(true),
        };
        assert_eq!(
            blank.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let over = UpdateCalendarTypeInput {
            name: Some("x".repeat(51)),
            ..UpdateCalendarTypeInput::default()
        };
        assert_eq!(
            over.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }
}
