use crate::error::{AppError, Refusal};

fn text(code: impl Into<String>, message: impl Into<String>) -> Refusal {
    Refusal {
        message: message.into(),
        ..Refusal::new(code)
    }
}

impl AppError {
    pub fn bad_request_text(message: impl Into<String>) -> Self {
        Self::BadRequest(text("", message))
    }

    pub fn bad_request_code(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::BadRequest(text(code, message))
    }

    pub fn unauthorized_text(message: impl Into<String>) -> Self {
        Self::Unauthorized(text("", message))
    }

    pub fn forbidden_text(message: impl Into<String>) -> Self {
        Self::Forbidden(text("", message))
    }

    pub fn forbidden_code(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Forbidden(text(code, message))
    }

    pub fn not_found_text(message: impl Into<String>) -> Self {
        Self::NotFound(text("", message))
    }

    pub fn not_found_code(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::NotFound(text(code, message))
    }

    pub fn conflict_text(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Conflict(text(code, message))
    }

    pub fn too_many_requests_code(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::TooManyRequests(text(code, message))
    }

    pub fn service_unavailable_text(message: impl Into<String>) -> Self {
        Self::ServiceUnavailable(text("", message))
    }
}
