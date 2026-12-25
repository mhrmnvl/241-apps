use platform_core::error::AppError;

pub(super) fn parse_uuid_param(raw: &str) -> Result<uuid::Uuid, AppError> {
    uuid::Uuid::parse_str(raw).map_err(|_| AppError::bad_request("INVALID_REQUEST"))
}
