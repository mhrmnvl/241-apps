use chrono::NaiveDate;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::gate_passes::domain::enums::{
    GatePassDirection, GatePassReasonCategory, GatePassStatus,
};

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateGatePassInput {
    pub student_id: Uuid,
    pub semester_id: Option<Uuid>,
    pub pass_date: Option<NaiveDate>,
    pub direction: GatePassDirection,
    pub reason_category: GatePassReasonCategory,
    pub reason: String,
    pub departure_time: String,
    pub expected_return_time: Option<String>,
    pub pickup_person_name: Option<String>,
    pub pickup_person_relation: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateGatePassInput {
    pub pass_date: Option<NaiveDate>,
    pub direction: Option<GatePassDirection>,
    pub reason_category: Option<GatePassReasonCategory>,
    pub reason: Option<String>,
    pub departure_time: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub expected_return_time: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub actual_return_time: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub pickup_person_name: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub pickup_person_relation: PatchField<String>,
    pub status: Option<GatePassStatus>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub notes: PatchField<String>,
}

fn check_len(value: &str, label: &str, max_chars: usize) -> Result<(), AppError> {
    if value.chars().count() > max_chars {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max_chars} karakter"
        )));
    }
    Ok(())
}

fn require_text(raw: &str, label: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request(format!("{label} wajib diisi")));
    }
    Ok(trimmed.to_owned())
}

fn trim_opt(raw: Option<String>) -> Option<String> {
    raw.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

fn validate_hh_mm(raw: &str) -> Result<String, AppError> {
    let t = raw.trim();
    let ok = t.split_once(':').is_some_and(|(h, m)| {
        h.len() == 2
            && m.len() == 2
            && h.bytes().all(|b| b.is_ascii_digit())
            && m.bytes().all(|b| b.is_ascii_digit())
            && h.parse::<u8>().is_ok_and(|v| v <= 23)
            && m.parse::<u8>().is_ok_and(|v| v <= 59)
    });
    ok.then(|| t.to_owned())
        .ok_or_else(|| AppError::bad_request("Format waktu harus HH:mm (00:00 sampai 23:59)"))
}

fn normalize_opt_hh_mm(field: PatchField<String>) -> Result<PatchField<String>, AppError> {
    match field.normalize() {
        PatchField::Set(v) => Ok(PatchField::Set(validate_hh_mm(&v)?)),
        other => Ok(other),
    }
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

impl CreateGatePassInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        self.reason = require_text(&self.reason, "Alasan izin")?;
        self.departure_time = validate_hh_mm(&self.departure_time)?;
        self.expected_return_time = trim_opt(self.expected_return_time)
            .map(|v| validate_hh_mm(&v))
            .transpose()?;
        self.pickup_person_name = trim_opt(self.pickup_person_name);
        if let Some(ref name) = self.pickup_person_name {
            check_len(name, "Nama penjemput", 150)?;
        }
        self.pickup_person_relation = trim_opt(self.pickup_person_relation);
        if let Some(ref rel) = self.pickup_person_relation {
            check_len(rel, "Hubungan penjemput", 60)?;
        }
        self.notes = trim_opt(self.notes);
        Ok(self)
    }
}

impl UpdateGatePassInput {
    pub(crate) fn validate(mut self) -> Result<Self, AppError> {
        if let Some(raw) = self.reason {
            self.reason = Some(require_text(&raw, "Alasan izin")?);
        }
        if let Some(raw) = self.departure_time {
            self.departure_time = Some(validate_hh_mm(&raw)?);
        }
        self.expected_return_time = normalize_opt_hh_mm(self.expected_return_time)?;
        self.actual_return_time = normalize_opt_hh_mm(self.actual_return_time)?;
        self.pickup_person_name =
            normalize_opt_len(self.pickup_person_name, "Nama penjemput", 150)?;
        self.pickup_person_relation =
            normalize_opt_len(self.pickup_person_relation, "Hubungan penjemput", 60)?;
        self.notes = self.notes.normalize();
        Ok(self)
    }
}
