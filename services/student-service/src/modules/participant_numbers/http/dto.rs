use platform_core::error::AppError;
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ParticipantNumberQuery {
    #[param(value_type = Option<Uuid>)]
    pub semester_id: Option<String>,
}

pub(crate) fn parse_optional_uuid(
    raw: Option<&str>,
    label: &str,
) -> Result<Option<Uuid>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    Uuid::parse_str(trimmed)
        .map(Some)
        .map_err(|_| AppError::bad_request("INVALID_FILTER").with("field", &label))
}
