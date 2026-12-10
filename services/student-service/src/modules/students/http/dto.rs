use platform_core::error::AppError;
use platform_core::pagination::SortOrder;
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::modules::students::domain::{StudentSortKey, StudentStatus};

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListStudentsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub search: Option<String>,
    #[param(value_type = Option<Uuid>)]
    pub semester_id: Option<String>,
    #[param(value_type = Option<Uuid>)]
    pub classroom_id: Option<String>,
    #[param(value_type = Option<StudentStatus>)]
    pub status: Option<String>,
    pub is_active: Option<bool>,
    pub sort_by: Option<StudentSortKey>,
    pub sort_order: Option<SortOrder>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ToggleActiveQuery {
    pub is_active: bool,
}

pub(crate) fn parse_optional_status(raw: Option<&str>) -> Result<Option<StudentStatus>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    StudentStatus::parse_query(trimmed).map(Some)
}

pub(crate) fn parse_optional_uuid(
    raw: Option<&str>,
    label: &str,
) -> Result<Option<Uuid>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    Uuid::parse_str(trimmed)
        .map(Some)
        .map_err(|_| AppError::bad_request(format!("Parameter {label} bukan UUID yang valid")))
}

pub(crate) fn parse_optional_clamped_limit(
    raw: Option<&str>,
    default: usize,
    min: usize,
    max: usize,
) -> Result<usize, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(default);
    };
    let parsed: i64 = trimmed
        .parse()
        .map_err(|_| AppError::bad_request("Parameter limit tidak valid"))?;
    let clamped = parsed.clamp(
        i64::try_from(min).unwrap_or(1),
        i64::try_from(max).unwrap_or(200),
    );
    Ok(usize::try_from(clamped).unwrap_or(default))
}
