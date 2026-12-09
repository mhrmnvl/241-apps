use std::collections::HashSet;

use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::day::Day;

pub(crate) const MAX_TYPE_CODE_CHARS: usize = 30;
pub(crate) const MAX_NAME_CHARS: usize = 100;
pub(crate) const MIN_DURATION_MINUTES: i32 = 1;
pub(crate) const MAX_DURATION_MINUTES: i32 = 600;
pub(crate) const DEFAULT_DURATION_MINUTES: i32 = 40;

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TimeSlotTypeDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub is_lesson: bool,
    pub days: Vec<Day>,
    pub default_duration_minutes: i32,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateTimeSlotTypeInput {
    pub code: String,
    pub name: String,
    pub is_lesson: Option<bool>,
    pub days: Option<Vec<Day>>,
    pub default_duration_minutes: Option<i32>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedCreateTimeSlotType {
    pub code: String,
    pub name: String,
    pub is_lesson: bool,
    pub days: Vec<Day>,
    pub default_duration_minutes: i32,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateTimeSlotTypeInput {
    pub code: Option<String>,
    pub name: Option<String>,
    pub is_lesson: Option<bool>,
    pub days: Option<Vec<Day>>,
    pub default_duration_minutes: Option<i32>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedUpdateTimeSlotType {
    pub code: Option<String>,
    pub name: Option<String>,
    pub is_lesson: Option<bool>,
    pub days: Option<Vec<Day>>,
    pub default_duration_minutes: Option<i32>,
}

pub(super) fn validate_non_empty(
    raw: &str,
    max_chars: usize,
    label: &str,
) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request(format!("{label} tidak boleh kosong")));
    }
    if trimmed.chars().count() > max_chars {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max_chars} karakter"
        )));
    }
    Ok(trimmed.to_owned())
}

fn validate_unique_days(days: Vec<Day>) -> Result<Vec<Day>, AppError> {
    let mut seen = HashSet::with_capacity(days.len());
    for &day in &days {
        if !seen.insert(day) {
            return Err(AppError::bad_request(
                "Daftar hari tidak boleh mengandung duplikat",
            ));
        }
    }
    Ok(days)
}

fn validate_duration(minutes: i32) -> Result<i32, AppError> {
    if !(MIN_DURATION_MINUTES..=MAX_DURATION_MINUTES).contains(&minutes) {
        return Err(AppError::bad_request(format!(
            "Durasi default harus antara {MIN_DURATION_MINUTES} dan {MAX_DURATION_MINUTES} menit"
        )));
    }
    Ok(minutes)
}

impl CreateTimeSlotTypeInput {
    pub(crate) fn validate(self) -> Result<ValidatedCreateTimeSlotType, AppError> {
        Ok(ValidatedCreateTimeSlotType {
            code: validate_non_empty(&self.code, MAX_TYPE_CODE_CHARS, "Kode tipe jam pelajaran")?,
            name: validate_non_empty(&self.name, MAX_NAME_CHARS, "Nama tipe jam pelajaran")?,
            is_lesson: self.is_lesson.unwrap_or(true),
            days: validate_unique_days(self.days.unwrap_or_default())?,
            default_duration_minutes: validate_duration(
                self.default_duration_minutes
                    .unwrap_or(DEFAULT_DURATION_MINUTES),
            )?,
        })
    }
}

impl UpdateTimeSlotTypeInput {
    pub(crate) fn validate(self) -> Result<ValidatedUpdateTimeSlotType, AppError> {
        Ok(ValidatedUpdateTimeSlotType {
            code: self
                .code
                .as_deref()
                .map(|v| validate_non_empty(v, MAX_TYPE_CODE_CHARS, "Kode tipe jam pelajaran"))
                .transpose()?,
            name: self
                .name
                .as_deref()
                .map(|v| validate_non_empty(v, MAX_NAME_CHARS, "Nama tipe jam pelajaran"))
                .transpose()?,
            is_lesson: self.is_lesson,
            days: self.days.map(validate_unique_days).transpose()?,
            default_duration_minutes: self
                .default_duration_minutes
                .map(validate_duration)
                .transpose()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_time_slot_types() -> TestResult {
        let valid = CreateTimeSlotTypeInput {
            code: " LESSON ".to_owned(),
            name: " Pelajaran ".to_owned(),
            is_lesson: None,
            days: None,
            default_duration_minutes: None,
        }
        .validate()?;
        assert_eq!(valid.code, "LESSON");
        assert!(valid.is_lesson);
        assert_eq!(valid.default_duration_minutes, 40);

        let dup = CreateTimeSlotTypeInput {
            code: "X".to_owned(),
            name: "X".to_owned(),
            is_lesson: Some(true),
            days: Some(vec![Day::Monday, Day::Monday]),
            default_duration_minutes: Some(40),
        }
        .validate();
        assert_eq!(
            dup.err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }
}
