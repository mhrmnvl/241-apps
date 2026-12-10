use std::collections::HashSet;

use chrono::NaiveDate;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::time_format::parse_flexible_date;

pub(crate) const MAX_NAME_CHARS: usize = 150;
pub(crate) const MAX_RANK_CHARS: usize = 50;
pub(crate) const MAX_ENROLLMENT_IDS: usize = 2000;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SaveAchievementInput {
    pub enrollment_id: Uuid,
    pub semester_id: Uuid,
    pub name: String,
    pub field_id: Option<Uuid>,
    pub level_id: Option<Uuid>,
    pub rank: Option<String>,
    pub achieved_on: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AchievementsByEnrollmentsInput {
    pub semester_id: Uuid,
    pub enrollment_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AchievementDto {
    pub id: Uuid,
    pub enrollment_id: Uuid,
    pub semester_id: Uuid,
    pub name: String,
    pub field_id: Option<Uuid>,
    pub field_name: Option<String>,
    pub level_id: Option<Uuid>,
    pub level_name: Option<String>,
    pub rank: Option<String>,
    pub achieved_on: Option<NaiveDate>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ValidatedAchievement {
    pub enrollment_id: Uuid,
    pub semester_id: Uuid,
    pub name: String,
    pub field_id: Option<Uuid>,
    pub level_id: Option<Uuid>,
    pub rank: Option<String>,
    pub achieved_on: Option<NaiveDate>,
}

pub(crate) fn validate_name(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("Nama prestasi wajib diisi"));
    }
    if trimmed.chars().count() > MAX_NAME_CHARS {
        return Err(AppError::bad_request(format!(
            "Nama prestasi maksimal {MAX_NAME_CHARS} karakter"
        )));
    }
    Ok(trimmed.to_owned())
}

pub(crate) fn validate_rank(raw: Option<String>) -> Result<Option<String>, AppError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > MAX_RANK_CHARS {
        return Err(AppError::bad_request(format!(
            "Peringkat prestasi maksimal {MAX_RANK_CHARS} karakter"
        )));
    }
    Ok(Some(trimmed.to_owned()))
}

pub(crate) fn parse_optional_date(raw: Option<String>) -> Result<Option<NaiveDate>, AppError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    parse_flexible_date(trimmed).map(Some)
}

pub(crate) fn validate_enrollment_ids(ids: &[Uuid]) -> Result<Vec<Uuid>, AppError> {
    if ids.len() > MAX_ENROLLMENT_IDS {
        return Err(AppError::bad_request(format!(
            "Maksimal {MAX_ENROLLMENT_IDS} pendaftaran per permintaan"
        )));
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

impl SaveAchievementInput {
    pub(crate) fn validate(self) -> Result<ValidatedAchievement, AppError> {
        Ok(ValidatedAchievement {
            enrollment_id: self.enrollment_id,
            semester_id: self.semester_id,
            name: validate_name(&self.name)?,
            field_id: self.field_id,
            level_id: self.level_id,
            rank: validate_rank(self.rank)?,
            achieved_on: parse_optional_date(self.achieved_on)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_name_rank_and_date() -> TestResult {
        let valid = SaveAchievementInput {
            enrollment_id: Uuid::new_v4(),
            semester_id: Uuid::new_v4(),
            name: "  Juara MTQ  ".to_owned(),
            field_id: None,
            level_id: None,
            rank: Some("  Juara 1  ".to_owned()),
            achieved_on: Some("2026-11-20T00:00:00Z".to_owned()),
        }
        .validate()?;
        assert_eq!(valid.name, "Juara MTQ");
        assert_eq!(valid.rank.as_deref(), Some("Juara 1"));
        assert_eq!(valid.achieved_on, NaiveDate::from_ymd_opt(2026, 11, 20));
        assert_eq!(validate_rank(Some("   ".to_owned()))?, None);
        assert_eq!(parse_optional_date(Some("  ".to_owned()))?, None);

        assert_eq!(
            validate_name("   ").err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        assert_eq!(
            validate_name(&"A".repeat(151))
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        assert_eq!(
            validate_rank(Some("R".repeat(51)))
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        assert_eq!(
            parse_optional_date(Some("not-a-date".to_owned()))
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }

    #[test]
    fn validates_and_dedups_enrollment_ids() -> TestResult {
        let id = Uuid::new_v4();
        assert_eq!(validate_enrollment_ids(&[])?, Vec::<Uuid>::new());
        assert_eq!(validate_enrollment_ids(&[id, id])?, vec![id]);
        let too_many: Vec<Uuid> = (0..2001).map(|_| Uuid::new_v4()).collect();
        assert_eq!(
            validate_enrollment_ids(&too_many)
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }
}
