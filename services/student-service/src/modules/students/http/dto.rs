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
    #[param(value_type = Option<Uuid>)]
    pub grade_id: Option<String>,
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
        .map_err(|_| AppError::bad_request("INVALID_FILTER").with("field", label))
}

pub(crate) fn parse_optional_limit(
    raw: Option<&str>,
    default: usize,
    max: usize,
) -> Result<usize, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(default);
    };
    let limit: usize = trimmed
        .parse()
        .map_err(|_| AppError::bad_request("FIELD_INVALID").with("field", "limit"))?;
    if !(1..=max).contains(&limit) {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "limit")
            .with("min", 1)
            .with("max", max));
    }
    Ok(limit)
}
