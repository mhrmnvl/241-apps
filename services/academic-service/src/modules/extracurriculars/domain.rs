use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::time_format::{format_hh_mm, parse_hh_mm};

pub(crate) const MAX_NAME_CHARS: usize = 100;
pub(crate) const MAX_DESCRIPTION_CHARS: usize = 500;
pub(crate) const MAX_PLACE_CHARS: usize = 100;
pub(crate) const MAX_SCHEDULES: usize = 14;
pub(crate) const MAX_ENROLLMENT_IDS: usize = 2000;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SaveExtracurricularScheduleInput {
    pub day_of_week: i32,
    pub start_time: String,
    pub end_time: String,
    pub place: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SaveExtracurricularInput {
    pub name: String,
    pub description: Option<String>,
    pub supervisor_employee_id: Option<Uuid>,
    pub schedules: Vec<SaveExtracurricularScheduleInput>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SaveExtracurricularMembersInput {
    pub expected_enrollment_ids: Vec<Uuid>,
    pub enrollment_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExtracurricularScheduleDto {
    pub id: Uuid,
    pub day_of_week: i32,
    pub start_time: String,
    pub end_time: String,
    pub place: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExtracurricularDto {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub supervisor_employee_id: Option<Uuid>,
    pub schedules: Vec<ExtracurricularScheduleDto>,
    pub member_count: i64,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExtracurricularRosterDto {
    pub id: Uuid,
    pub name: String,
    pub supervisor_employee_id: Option<Uuid>,
    pub enrollment_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ValidatedSchedule {
    pub day_of_week: i32,
    pub start_time: String,
    pub end_time: String,
    pub place: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ValidatedExtracurricular {
    pub name: String,
    pub description: Option<String>,
    pub supervisor_employee_id: Option<Uuid>,
    pub schedules: Vec<ValidatedSchedule>,
}

pub(crate) fn validate_name(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "extracurricularName"));
    }
    if trimmed.chars().count() > MAX_NAME_CHARS {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "extracurricularName")
            .with("max", MAX_NAME_CHARS));
    }
    Ok(trimmed.to_owned())
}

pub(crate) fn validate_optional_text(
    raw: Option<String>,
    max_chars: usize,
    label: &str,
) -> Result<Option<String>, AppError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > max_chars {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", label)
            .with("max", max_chars));
    }
    Ok(Some(trimmed.to_owned()))
}

pub(crate) fn validate_schedule(
    input: SaveExtracurricularScheduleInput,
) -> Result<ValidatedSchedule, AppError> {
    if !(1..=7).contains(&input.day_of_week) {
        return Err(AppError::bad_request("INVALID_PRACTICE_SCHEDULE"));
    }
    let start = parse_hh_mm(&input.start_time)?;
    let end = parse_hh_mm(&input.end_time)?;
    if end <= start {
        return Err(AppError::bad_request("INVALID_PRACTICE_SCHEDULE"));
    }
    let place = validate_optional_text(input.place, MAX_PLACE_CHARS, "practicePlace")?;
    Ok(ValidatedSchedule {
        day_of_week: input.day_of_week,
        start_time: format_hh_mm(start),
        end_time: format_hh_mm(end),
        place,
    })
}

pub(crate) fn validate_enrollment_ids(ids: &[Uuid]) -> Result<Vec<Uuid>, AppError> {
    if ids.len() > MAX_ENROLLMENT_IDS {
        return Err(AppError::bad_request("TOO_MANY_MEMBERS").with("max", MAX_ENROLLMENT_IDS));
    }
    let mut seen = HashSet::with_capacity(ids.len());
    let mut unique = Vec::with_capacity(ids.len());
    for &id in ids {
        if seen.insert(id) {
            unique.push(id);
        }
    }
    Ok(unique)
}

impl SaveExtracurricularInput {
    pub(crate) fn validate(self) -> Result<ValidatedExtracurricular, AppError> {
        let name = validate_name(&self.name)?;
        let description = validate_optional_text(
            self.description,
            MAX_DESCRIPTION_CHARS,
            "extracurricularDescription",
        )?;
        if self.schedules.len() > MAX_SCHEDULES {
            return Err(
                AppError::bad_request("TOO_MANY_PRACTICE_SCHEDULES").with("max", MAX_SCHEDULES)
            );
        }
        let schedules = self
            .schedules
            .into_iter()
            .map(validate_schedule)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(ValidatedExtracurricular {
            name,
            description,
            supervisor_employee_id: self.supervisor_employee_id,
            schedules,
        })
    }
}

#[cfg(test)]
mod tests {
    use http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_name_description_and_schedules() -> TestResult {
        let valid = SaveExtracurricularInput {
            name: "  Pramuka  ".to_owned(),
            description: Some("   ".to_owned()),
            supervisor_employee_id: None,
            schedules: vec![SaveExtracurricularScheduleInput {
                day_of_week: 6,
                start_time: "14:00".to_owned(),
                end_time: "15:30".to_owned(),
                place: Some("  Lapangan  ".to_owned()),
            }],
        }
        .validate()?;
        assert_eq!(valid.name, "Pramuka");
        assert_eq!(valid.description, None);
        assert_eq!(valid.schedules[0].place.as_deref(), Some("Lapangan"));

        assert_eq!(
            validate_name("   ").err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        assert_eq!(
            validate_name(&"A".repeat(101))
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        assert_eq!(
            validate_optional_text(Some("B".repeat(501)), MAX_DESCRIPTION_CHARS, "Deskripsi")
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }

    #[test]
    fn rejects_invalid_schedules_and_dedups_enrollment_ids() -> TestResult {
        let bad_cases = [
            (0, "14:00", "15:00", None),
            (8, "14:00", "15:00", None),
            (2, "15:00", "15:00", None),
            (2, "16:00", "15:00", None),
            (2, "7:00", "08:00", None),
            (2, "14:00", "15:00", Some("P".repeat(101))),
        ];
        for (day_of_week, start_time, end_time, place) in bad_cases {
            let res = validate_schedule(SaveExtracurricularScheduleInput {
                day_of_week,
                start_time: start_time.to_owned(),
                end_time: end_time.to_owned(),
                place,
            });
            assert_eq!(
                res.err().map(|e| e.status_code()),
                Some(StatusCode::BAD_REQUEST)
            );
        }

        let too_many_scheds = (0..15)
            .map(|_| SaveExtracurricularScheduleInput {
                day_of_week: 1,
                start_time: "14:00".to_owned(),
                end_time: "15:00".to_owned(),
                place: None,
            })
            .collect();
        let res = SaveExtracurricularInput {
            name: "Valid".to_owned(),
            description: None,
            supervisor_employee_id: None,
            schedules: too_many_scheds,
        }
        .validate();
        assert_eq!(
            res.err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let id1 = Uuid::new_v4();
        let id2 = Uuid::new_v4();
        assert_eq!(validate_enrollment_ids(&[id1, id2, id1])?, vec![id1, id2]);
        let too_many_ids: Vec<Uuid> = (0..2001).map(|_| Uuid::new_v4()).collect();
        assert_eq!(
            validate_enrollment_ids(&too_many_ids)
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }

    #[test]
    fn requires_schedules_field_in_json() {
        assert!(serde_json::from_str::<SaveExtracurricularInput>(r#"{"name":"Pramuka"}"#).is_err());
    }
}
