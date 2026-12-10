use std::collections::HashSet;

use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

const MAX_WEEKLY_HOLIDAYS: usize = 7;
const MIN_WEEKDAY: i32 = 0;
const MAX_WEEKDAY: i32 = 6;
const MIN_PASSING_SCORE: i32 = 1;
const MAX_PASSING_SCORE: i32 = 100;
const MAX_SCHOOL_NAME_CHARS: usize = 150;
const MAX_SCHOOL_ADDRESS_CHARS: usize = 400;

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AcademicSettingDto {
    pub id: Uuid,
    pub weekly_holidays: Vec<i32>,
    pub default_passing_score: i32,
    pub school_name: Option<String>,
    pub school_address: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AcademicSettingSummaryDto {
    pub default_passing_score: i32,
    pub weekly_holidays: Vec<i32>,
    pub school_name: Option<String>,
    pub school_address: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateAcademicSettingInput {
    pub weekly_holidays: Option<Vec<i32>>,
    pub default_passing_score: Option<i32>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub school_name: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub school_address: PatchField<String>,
}

fn validate_weekly_holidays(days: &[i32]) -> Result<(), AppError> {
    if days.len() > MAX_WEEKLY_HOLIDAYS {
        return Err(AppError::bad_request("Hari libur mingguan maksimal 7 hari"));
    }
    let mut seen = HashSet::with_capacity(days.len());
    for &day in days {
        if !(MIN_WEEKDAY..=MAX_WEEKDAY).contains(&day) {
            return Err(AppError::bad_request(
                "Hari libur mingguan harus berada pada rentang 0 sampai 6",
            ));
        }
        if !seen.insert(day) {
            return Err(AppError::bad_request(
                "Hari libur mingguan tidak boleh duplikat",
            ));
        }
    }
    Ok(())
}

fn validate_passing_score(score: i32) -> Result<i32, AppError> {
    if !(MIN_PASSING_SCORE..=MAX_PASSING_SCORE).contains(&score) {
        return Err(AppError::bad_request(
            "KKM bawaan harus berada pada rentang 1 sampai 100",
        ));
    }
    Ok(score)
}

fn validate_patch_max_chars(
    field: PatchField<String>,
    label: &str,
    max_chars: usize,
) -> Result<PatchField<String>, AppError> {
    let normalized = field.normalize();
    if let PatchField::Set(ref value) = normalized
        && value.chars().count() > max_chars
    {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max_chars} karakter"
        )));
    }
    Ok(normalized)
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
        self.school_name =
            validate_patch_max_chars(self.school_name, "Nama sekolah", MAX_SCHOOL_NAME_CHARS)?;
        self.school_address = validate_patch_max_chars(
            self.school_address,
            "Alamat sekolah",
            MAX_SCHOOL_ADDRESS_CHARS,
        )?;
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validate_accepts_valid_payload_and_normalizes_blank_patch_fields() -> TestResult {
        let input = UpdateAcademicSettingInput {
            weekly_holidays: Some(vec![0, 6]),
            default_passing_score: Some(75),
            school_name: PatchField::Set("  MTs 241  ".to_owned()),
            school_address: PatchField::Set("   ".to_owned()),
        }
        .validate()?;
        assert_eq!(input.weekly_holidays, Some(vec![0, 6]));
        assert_eq!(input.default_passing_score, Some(75));
        assert_eq!(input.school_name, PatchField::Set("MTs 241".to_owned()));
        assert_eq!(input.school_address, PatchField::Clear);
        Ok(())
    }

    #[test]
    fn validate_rejects_invalid_holidays_score_and_lengths() {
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
            UpdateAcademicSettingInput {
                school_name: PatchField::Set("a".repeat(151)),
                ..UpdateAcademicSettingInput::default()
            },
            UpdateAcademicSettingInput {
                school_address: PatchField::Set("b".repeat(401)),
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
