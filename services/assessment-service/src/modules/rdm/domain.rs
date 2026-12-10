use std::collections::HashSet;

use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

pub use super::domain_match::{RosterStudent, StudentMatchResult, StudentMatchRow, match_students};
pub use super::domain_naming::{build_filled_file_name, has_xlsx_extension};
use crate::shared::types::AssessmentType;

pub const RDM_MAX_UPLOAD_BYTES: usize = 2 * 1024 * 1024;
pub const RDM_MAX_SUMATIF_SHEETS: usize = 15;
pub const RDM_DEFAULT_MAX_SCORE: f64 = 100.0;
pub const RDM_MAX_NAME_LENGTH: usize = 100;
pub const RDM_COMPONENT_NAME_MAX_LENGTH: usize = 50;
pub const RDM_MAX_UNCOMPRESSED_BYTES: usize = 30 * 1024 * 1024;
pub const RDM_MAX_MATERIAL_LENGTH: usize = 500;
pub const RDM_XLSX_MIME: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
pub const RDM_OCTET_STREAM_MIME: &str = "application/octet-stream";
pub const INVALID_TEMPLATE_MESSAGE: &str = "File ini bukan template RDM";
pub const DECOMPRESSED_TOO_LARGE_MESSAGE: &str = "File terlalu besar setelah diekstrak";
pub const NAME_CONFLICT_MESSAGE: &str = "Nama penilaian sudah dipakai di kelas dan mapel ini";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum RdmKind {
    Sumatif,
    Sas,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RdmSetting {
    pub sumatif_types: Vec<AssessmentType>,
    pub sas_type: AssessmentType,
}

pub fn default_rdm_setting() -> RdmSetting {
    RdmSetting {
        sumatif_types: vec![
            AssessmentType::Daily,
            AssessmentType::Assignment,
            AssessmentType::Practical,
            AssessmentType::Midterm,
        ],
        sas_type: AssessmentType::Final,
    }
}

pub fn validate_rdm_setting(setting: &RdmSetting) -> Result<(), AppError> {
    if setting.sumatif_types.is_empty() {
        return Err(AppError::bad_request(
            "Pilih minimal satu jenis penilaian untuk Sumatif",
        ));
    }
    let unique: HashSet<AssessmentType> = setting.sumatif_types.iter().copied().collect();
    if unique.len() != setting.sumatif_types.len() {
        return Err(AppError::bad_request(
            "Jenis penilaian Sumatif tidak boleh ganda",
        ));
    }
    if unique.contains(&setting.sas_type) {
        return Err(AppError::bad_request(
            "Jenis penilaian SAS tidak boleh juga dipakai untuk Sumatif",
        ));
    }
    Ok(())
}

pub fn to_rdm_value(score: f64, max_score: f64) -> i32 {
    if max_score <= 0.0 || !score.is_finite() || !max_score.is_finite() {
        return 0;
    }
    let scaled = (((score / max_score) * 100.0) * 1_000_000.0).round() / 1_000_000.0;
    let rounded = (scaled + 0.5).floor().clamp(0.0, 100.0);
    #[expect(clippy::cast_possible_truncation, reason = "clamped to 0..=100")]
    {
        rounded as i32
    }
}

pub fn from_rdm_value(value: i32, max_score: f64) -> f64 {
    if max_score <= 0.0 || !max_score.is_finite() {
        return 0.0;
    }
    let raw = (f64::from(value) / 100.0) * max_score;
    (raw * 1_000_000.0).round() / 1_000_000.0
}

pub fn is_rdm_no_op(stored: Option<f64>, value: i32, max_score: f64) -> bool {
    stored.is_some_and(|score| to_rdm_value(score, max_score) == value)
}

fn is_sumatif_sheet_name(name: &str) -> bool {
    name.strip_prefix("SUM ").is_some_and(|rest| {
        matches!(
            rest,
            "1" | "2"
                | "3"
                | "4"
                | "5"
                | "6"
                | "7"
                | "8"
                | "9"
                | "10"
                | "11"
                | "12"
                | "13"
                | "14"
                | "15"
        )
    })
}

pub fn detect_rdm_kind(sheet_names: &[String]) -> Result<RdmKind, AppError> {
    if sheet_names.len() == 1 && sheet_names[0] == "SAS 1" {
        return Ok(RdmKind::Sas);
    }
    let unique: HashSet<&str> = sheet_names.iter().map(String::as_str).collect();
    if !sheet_names.is_empty()
        && unique.len() == sheet_names.len()
        && sheet_names.iter().all(|name| is_sumatif_sheet_name(name))
    {
        return Ok(RdmKind::Sumatif);
    }
    Err(AppError::bad_request(INVALID_TEMPLATE_MESSAGE))
}

pub fn normalize_student_id_str(raw: &str) -> String {
    raw.trim().to_owned()
}

pub fn normalize_student_id_digits(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return String::new();
    }
    let stripped = trimmed.trim_start_matches('0');
    if stripped.is_empty() {
        "0".to_owned()
    } else {
        stripped.to_owned()
    }
}

pub fn normalize_student_id_f64(raw: f64) -> String {
    if !raw.is_finite() || raw < 0.0 || raw.fract() != 0.0 {
        return String::new();
    }
    format!("{raw:.0}")
}

pub fn same_name(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}
