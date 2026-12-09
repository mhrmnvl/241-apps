use chrono::NaiveDate;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::activities::domain::enums::{ActivityCategory, ActivityStatus};

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateActivityInput {
    pub title: String,
    pub category: ActivityCategory,
    pub semester_id: Option<Uuid>,
    pub academic_year_label: Option<String>,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub location: Option<String>,
    pub pic_user_id: Option<Uuid>,
    pub participant_count: Option<i32>,
    pub status: Option<ActivityStatus>,
    pub summary: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateActivityInput {
    pub title: Option<String>,
    pub category: Option<ActivityCategory>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub semester_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub academic_year_label: PatchField<String>,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub location: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub pic_user_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<i32>)]
    pub participant_count: PatchField<i32>,
    pub status: Option<ActivityStatus>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub summary: PatchField<String>,
}

pub(crate) fn check_len(value: &str, label: &str, max_chars: usize) -> Result<(), AppError> {
    if value.chars().count() > max_chars {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max_chars} karakter"
        )));
    }
    Ok(())
}

pub(crate) fn require_text(raw: &str, label: &str, max_chars: usize) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request(format!("{label} wajib diisi")));
    }
    check_len(trimmed, label, max_chars)?;
    Ok(trimmed.to_owned())
}

pub(crate) fn trim_opt(raw: Option<String>) -> Option<String> {
    raw.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

fn normalize_opt_len(
    field: PatchField<String>,
    label: &str,
    max_chars: usize,
) -> Result<PatchField<String>, AppError> {
    let normalized = field.normalize();
    if let PatchField::Set(ref v) = normalized {
        check_len(v, label, max_chars)?;
    }
    Ok(normalized)
}

pub(crate) fn validate_date_range(start: NaiveDate, end: NaiveDate) -> Result<(), AppError> {
    if end < start {
        return Err(AppError::bad_request(
            "Tanggal selesai harus sama dengan atau setelah tanggal mulai",
        ));
    }
    Ok(())
}

fn validate_participant_count(count: i32) -> Result<i32, AppError> {
    (count >= 0)
        .then_some(count)
        .ok_or_else(|| AppError::bad_request("Jumlah peserta tidak boleh negatif"))
}

impl CreateActivityInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        self.title = require_text(&self.title, "Judul kegiatan", 200)?;
        self.academic_year_label = trim_opt(self.academic_year_label);
        if let Some(ref ay) = self.academic_year_label {
            check_len(ay, "Label tahun ajaran", 30)?;
        }
        validate_date_range(self.start_date, self.end_date)?;
        self.location = trim_opt(self.location);
        if let Some(ref loc) = self.location {
            check_len(loc, "Lokasi kegiatan", 200)?;
        }
        self.participant_count = self
            .participant_count
            .map(validate_participant_count)
            .transpose()?;
        self.summary = trim_opt(self.summary);
        Ok(self)
    }
}

impl UpdateActivityInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        if let Some(raw) = self.title {
            self.title = Some(require_text(&raw, "Judul kegiatan", 200)?);
        }
        self.academic_year_label =
            normalize_opt_len(self.academic_year_label, "Label tahun ajaran", 30)?;
        if let (Some(start), Some(end)) = (self.start_date, self.end_date) {
            validate_date_range(start, end)?;
        }
        self.location = normalize_opt_len(self.location, "Lokasi kegiatan", 200)?;
        if let PatchField::Set(count) = self.participant_count {
            validate_participant_count(count)?;
        }
        self.summary = self.summary.normalize();
        Ok(self)
    }
}
