use std::collections::HashSet;

use jiff::Timestamp;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

const MAX_WEEKLY_HOLIDAYS: usize = 7;
const MIN_WEEKDAY: i32 = 0;
const MAX_WEEKDAY: i32 = 6;
const MIN_PASSING_SCORE: i32 = 1;
const MAX_PASSING_SCORE: i32 = 100;

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AcademicSettingDto {
    pub id: Uuid,
    pub weekly_holidays: Vec<i32>,
    pub default_passing_score: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AcademicSettingSummaryDto {
    pub default_passing_score: i32,
    pub weekly_holidays: Vec<i32>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateAcademicSettingInput {
    pub weekly_holidays: Option<Vec<i32>>,
    pub default_passing_score: Option<i32>,
}

fn validate_weekly_holidays(days: &[i32]) -> Result<(), AppError> {
    if days.len() > MAX_WEEKLY_HOLIDAYS {
        return Err(AppError::bad_request("TOO_MANY_WEEKLY_HOLIDAYS"));
    }
    let mut seen = HashSet::with_capacity(days.len());
    for &day in days {
        if !(MIN_WEEKDAY..=MAX_WEEKDAY).contains(&day) {
            return Err(AppError::bad_request("WEEKLY_HOLIDAY_OUT_OF_RANGE"));
        }
        if !seen.insert(day) {
            return Err(AppError::bad_request("DUPLICATE_WEEKLY_HOLIDAY"));
        }
    }
    Ok(())
}

fn validate_passing_score(score: i32) -> Result<i32, AppError> {
    if !(MIN_PASSING_SCORE..=MAX_PASSING_SCORE).contains(&score) {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "defaultPassingScore")
            .with("min", MIN_PASSING_SCORE)
            .with("max", MAX_PASSING_SCORE));
    }
    Ok(score)
}

impl UpdateAcademicSettingInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        if let Some(ref days) = self.weekly_holidays {
            validate_weekly_holidays(days)?;
        }
        self.default_passing_score = self
            .default_passing_score
            .map(validate_passing_score)
            .transpose()?;
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validate_accepts_valid_payload() -> TestResult {
        let input = UpdateAcademicSettingInput {
            weekly_holidays: Some(vec![0, 6]),
            default_passing_score: Some(75),
        }
        .validate()?;
        assert_eq!(input.weekly_holidays, Some(vec![0, 6]));
        assert_eq!(input.default_passing_score, Some(75));
        Ok(())
    }

    #[test]
    fn validate_rejects_invalid_holidays_and_score() {
        let cases = [
            UpdateAcademicSettingInput {
                weekly_holidays: Some(vec![7]),
                ..UpdateAcademicSettingInput::default()
            },
            UpdateAcademicSettingInput {
                weekly_holidays: Some(vec![0, 0]),
                ..UpdateAcademicSettingInput::default()
            },
            UpdateAcademicSettingInput {
                weekly_holidays: Some(vec![0, 1, 2, 3, 4, 5, 6, 0]),
                ..UpdateAcademicSettingInput::default()
            },
            UpdateAcademicSettingInput {
                default_passing_score: Some(0),
                ..UpdateAcademicSettingInput::default()
            },
            UpdateAcademicSettingInput {
                default_passing_score: Some(101),
                ..UpdateAcademicSettingInput::default()
            },
        ];
        for case in cases {
            assert_eq!(
                case.validate().err().map(|e| e.status_code()),
                Some(StatusCode::BAD_REQUEST)
            );
        }
    }
}
