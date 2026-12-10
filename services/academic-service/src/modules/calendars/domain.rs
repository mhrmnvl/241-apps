use std::collections::HashSet;

use chrono::{NaiveDate, NaiveTime};
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::dtos::{ValidatedCreateAcademicCalendar, ValidatedUpdateAcademicCalendar};
use crate::shared::time_format::{parse_flexible_date, parse_hh_mm};

pub(crate) const MAX_TITLE_CHARS: usize = 200;
pub(crate) const MAX_BULK_DELETE_IDS: usize = 200;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateAcademicCalendarInput {
    pub academic_year_id: Uuid,
    pub semester_id: Option<Uuid>,
    pub title: String,
    pub type_id: Uuid,
    pub start_date: String,
    pub end_date: String,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub description: Option<String>,
    pub classroom_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateAcademicCalendarInput {
    pub academic_year_id: Option<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub semester_id: PatchField<Uuid>,
    pub title: Option<String>,
    pub type_id: Option<Uuid>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub start_time: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub end_time: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub description: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<Vec<Uuid>>)]
    pub classroom_ids: PatchField<Vec<Uuid>>,
}

pub(crate) fn validate_title(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("Judul kalender akademik wajib diisi"));
    }
    if trimmed.chars().count() > MAX_TITLE_CHARS {
        return Err(AppError::bad_request(format!(
            "Judul kalender akademik maksimal {MAX_TITLE_CHARS} karakter"
        )));
    }
    Ok(trimmed.to_owned())
}

pub(crate) fn normalize_optional_text(raw: Option<String>) -> Option<String> {
    raw.and_then(|value| {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_owned())
        }
    })
}

pub(crate) fn validate_date_range(
    start_date: NaiveDate,
    end_date: NaiveDate,
) -> Result<(), AppError> {
    if end_date < start_date {
        return Err(AppError::bad_request(
            "Tanggal selesai tidak boleh sebelum tanggal mulai",
        ));
    }
    Ok(())
}

pub(crate) fn validate_time_pair(
    start_time: Option<NaiveTime>,
    end_time: Option<NaiveTime>,
) -> Result<(), AppError> {
    match (start_time, end_time) {
        (None, None) => Ok(()),
        (Some(start), Some(end)) if end > start => Ok(()),
        (Some(_), Some(_)) => Err(AppError::bad_request(
            "Waktu selesai harus lebih besar dari waktu mulai",
        )),
        _ => Err(AppError::bad_request(
            "Waktu mulai dan waktu selesai harus diisi berpasangan",
        )),
    }
}

pub(crate) fn dedup_uuids(ids: &[Uuid]) -> Vec<Uuid> {
    let mut seen = HashSet::with_capacity(ids.len());
    let mut unique = Vec::with_capacity(ids.len());
    for &id in ids {
        if seen.insert(id) {
            unique.push(id);
        }
    }
    unique
}

pub(crate) fn validate_bulk_delete_ids(ids: &[Uuid]) -> Result<Vec<Uuid>, AppError> {
    if ids.is_empty() {
        return Err(AppError::bad_request(
            "Daftar ID kalender akademik tidak boleh kosong",
        ));
    }
    if ids.len() > MAX_BULK_DELETE_IDS {
        return Err(AppError::bad_request(format!(
            "Maksimal {MAX_BULK_DELETE_IDS} ID kalender akademik per permintaan"
        )));
    }
    Ok(dedup_uuids(ids))
}

pub(crate) fn merge_patch_opt<T: Copy>(current: Option<T>, patch: &PatchField<T>) -> Option<T> {
    match patch {
        PatchField::Unchanged => current,
        PatchField::Clear => None,
        PatchField::Set(value) => Some(*value),
    }
}

fn parse_patch_time(field: PatchField<String>) -> Result<PatchField<NaiveTime>, AppError> {
    match field {
        PatchField::Unchanged => Ok(PatchField::Unchanged),
        PatchField::Clear => Ok(PatchField::Clear),
        PatchField::Set(raw) => Ok(PatchField::Set(parse_hh_mm(&raw)?)),
    }
}

impl CreateAcademicCalendarInput {
    pub(crate) fn validate(self) -> Result<ValidatedCreateAcademicCalendar, AppError> {
        let title = validate_title(&self.title)?;
        let start_date = parse_flexible_date(&self.start_date)?;
        let end_date = parse_flexible_date(&self.end_date)?;
        validate_date_range(start_date, end_date)?;
        let start_time = self.start_time.as_deref().map(parse_hh_mm).transpose()?;
        let end_time = self.end_time.as_deref().map(parse_hh_mm).transpose()?;
        validate_time_pair(start_time, end_time)?;
        Ok(ValidatedCreateAcademicCalendar {
            academic_year_id: self.academic_year_id,
            semester_id: self.semester_id,
            title,
            type_id: self.type_id,
            start_date,
            end_date,
            start_time,
            end_time,
            description: normalize_optional_text(self.description),
            classroom_ids: self
                .classroom_ids
                .as_deref()
                .map_or_else(Vec::new, dedup_uuids),
        })
    }
}

impl UpdateAcademicCalendarInput {
    pub(crate) fn validate(self) -> Result<ValidatedUpdateAcademicCalendar, AppError> {
        Ok(ValidatedUpdateAcademicCalendar {
            academic_year_id: self.academic_year_id,
            semester_id: self.semester_id,
            title: self.title.as_deref().map(validate_title).transpose()?,
            type_id: self.type_id,
            start_date: self
                .start_date
                .as_deref()
                .map(parse_flexible_date)
                .transpose()?,
            end_date: self
                .end_date
                .as_deref()
                .map(parse_flexible_date)
                .transpose()?,
            start_time: parse_patch_time(self.start_time)?,
            end_time: parse_patch_time(self.end_time)?,
            description: self.description.normalize(),
            classroom_ids: match self.classroom_ids {
                PatchField::Unchanged => None,
                PatchField::Clear => Some(Vec::new()),
                PatchField::Set(ids) => Some(dedup_uuids(&ids)),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_title_dates_and_hours() -> TestResult {
        assert_eq!(validate_title("  UTS  ")?, "UTS");
        assert_eq!(
            validate_title("   ").err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        assert_eq!(
            validate_title(&"A".repeat(201))
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let d1 = NaiveDate::from_ymd_opt(2025, 10, 5).ok_or("d1")?;
        let d2 = NaiveDate::from_ymd_opt(2025, 10, 4).ok_or("d2")?;
        validate_date_range(d1, d1)?;
        assert_eq!(
            validate_date_range(d1, d2).err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let t1 = NaiveTime::from_hms_opt(8, 0, 0).ok_or("t1")?;
        let t2 = NaiveTime::from_hms_opt(10, 0, 0).ok_or("t2")?;
        validate_time_pair(None, None)?;
        validate_time_pair(Some(t1), Some(t2))?;
        for bad in [
            (Some(t1), None),
            (None, Some(t2)),
            (Some(t1), Some(t1)),
            (Some(t2), Some(t1)),
        ] {
            assert_eq!(
                validate_time_pair(bad.0, bad.1)
                    .err()
                    .map(|e| e.status_code()),
                Some(StatusCode::BAD_REQUEST)
            );
        }
        Ok(())
    }

    #[test]
    fn validates_patch_fields_and_bulk_delete_ids() -> TestResult {
        let patch: UpdateAcademicCalendarInput = serde_json::from_str(
            r#"{"startTime":null,"endTime":"11:00","description":"  ","semesterId":null,"classroomIds":null}"#,
        )?;
        let validated = patch.validate()?;
        assert_eq!(validated.start_time, PatchField::Clear);
        assert_eq!(
            validated.end_time,
            PatchField::Set(NaiveTime::from_hms_opt(11, 0, 0).ok_or("t")?)
        );
        assert_eq!(validated.description, PatchField::Clear);
        assert_eq!(validated.semester_id, PatchField::Clear);
        assert_eq!(validated.classroom_ids, Some(Vec::new()));

        let omitted: UpdateAcademicCalendarInput = serde_json::from_str(r#"{"title":"Test"}"#)?;
        assert_eq!(omitted.validate()?.classroom_ids, None);

        let id = Uuid::new_v4();
        assert_eq!(validate_bulk_delete_ids(&[id, id])?, vec![id]);
        assert_eq!(
            validate_bulk_delete_ids(&[]).err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        let too_many: Vec<Uuid> = (0..201).map(|_| Uuid::new_v4()).collect();
        assert_eq!(
            validate_bulk_delete_ids(&too_many)
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }
}
