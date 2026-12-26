use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use utoipa::ToSchema;

pub use super::domain_match::{RosterStudent, StudentMatchResult, StudentMatchRow, match_students};
pub use super::domain_naming::{build_filled_file_name, has_xlsx_extension};
pub use crate::shared::grading_rdm::to_rdm_value;
use crate::shared::types::AssessmentType;
use crate::shared::xlsx::zip_archive::XlsxError;

pub const RDM_MAX_UPLOAD_BYTES: usize = 2 * 1024 * 1024;
pub const RDM_MAX_SUMMATIVE_SHEETS: usize = 15;
pub const RDM_DEFAULT_MAX_SCORE: f64 = 100.0;
pub const RDM_MAX_NAME_LENGTH: usize = 100;
pub const RDM_COMPONENT_NAME_MAX_LENGTH: usize = 50;
pub const RDM_MAX_UNCOMPRESSED_BYTES: usize = 30 * 1024 * 1024;
pub const RDM_MAX_MATERIAL_LENGTH: usize = 500;
pub const RDM_XLSX_MIME: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
pub const RDM_OCTET_STREAM_MIME: &str = "application/octet-stream";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum RdmKind {
    Summative,
    Sas,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RdmSetting {
    pub summative_types: Vec<AssessmentType>,
    pub sas_type: AssessmentType,
}

pub fn default_rdm_setting() -> RdmSetting {
    RdmSetting {
        summative_types: vec![
            AssessmentType::Daily,
            AssessmentType::Assignment,
            AssessmentType::Practical,
            AssessmentType::Midterm,
        ],
        sas_type: AssessmentType::Final,
    }
}

pub fn validate_rdm_setting(setting: &RdmSetting) -> Result<(), AppError> {
    if setting.summative_types.is_empty() {
        return Err(AppError::bad_request("SUMMATIVE_TYPES_REQUIRED"));
    }
    let unique: HashSet<AssessmentType> = setting.summative_types.iter().copied().collect();
    if unique.len() != setting.summative_types.len() {
        return Err(AppError::bad_request("DUPLICATE_SUMMATIVE_TYPE"));
    }
    if unique.contains(&setting.sas_type) {
        return Err(AppError::bad_request("FINAL_TYPE_USED_AS_SUMMATIVE"));
    }
    Ok(())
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

fn is_summative_sheet_name(name: &str) -> bool {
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
        && sheet_names.iter().all(|name| is_summative_sheet_name(name))
    {
        return Ok(RdmKind::Summative);
    }
    Err(AppError::bad_request("NOT_RDM_TEMPLATE"))
}

pub fn same_name(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

pub(super) fn workbook_error(err: XlsxError) -> AppError {
    match err {
        XlsxError::Invalid => AppError::bad_request("NOT_RDM_TEMPLATE"),
        XlsxError::TooLarge => AppError::bad_request("UNCOMPRESSED_FILE_TOO_LARGE"),
        XlsxError::Write(reason) => AppError::internal(reason),
    }
}
