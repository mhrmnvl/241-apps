use platform_core::error::AppError;
use serde::de::DeserializeOwned;

pub(super) fn parse_json_body<T: DeserializeOwned>(body: &[u8]) -> Result<T, AppError> {
    serde_json::from_slice(body)
        .map_err(|err| AppError::unprocessable("INVALID_BODY").with("detail", err.to_string()))
}

pub(super) fn parse_uuid_param(raw: &str) -> Result<uuid::Uuid, AppError> {
    uuid::Uuid::parse_str(raw).map_err(|_| AppError::bad_request("INVALID_REQUEST"))
}
