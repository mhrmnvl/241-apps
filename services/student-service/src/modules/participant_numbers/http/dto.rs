use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use platform_core::error::{AppError, ErrorEnvelope};
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::modules::participant_numbers::use_cases::issue::IssueParticipantNumbersError;

pub(crate) const INVALID_SEMESTER_METADATA_CODE: &str = "INVALID_SEMESTER_METADATA";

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
        .map_err(|_| AppError::bad_request(format!("Parameter {label} bukan UUID yang valid")))
}

impl IntoResponse for IssueParticipantNumbersError {
    fn into_response(self) -> Response {
        match self {
            Self::InvalidSemesterMetadata(message) => {
                let status = StatusCode::UNPROCESSABLE_ENTITY;
                let body = ErrorEnvelope {
                    status_code: status.as_u16(),
                    code: Some(INVALID_SEMESTER_METADATA_CODE.to_owned()),
                    message,
                    error: None,
                    data: None,
                };
                (status, Json(body)).into_response()
            }
            Self::App(err) => err.into_response(),
        }
    }
}
