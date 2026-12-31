use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use thiserror::Error;
use utoipa::ToSchema;

#[derive(Debug, Clone, Default, PartialEq, Eq, Error, Serialize, Deserialize, ToSchema)]
#[error("{message}")]
pub struct Refusal {
    pub code: String,
    pub message: String,
    #[schema(value_type = HashMap<String, Value>)]
    pub data: Map<String, Value>,
}

impl Refusal {
    pub fn new(code: impl Into<String>) -> Self {
        let code = code.into();
        let mut message = code.replace('_', " ").to_lowercase();
        if let Some(first) = message.get_mut(..1) {
            first.make_ascii_uppercase();
        }
        Self {
            code,
            message,
            data: Map::new(),
        }
    }

    #[must_use]
    pub fn with(mut self, name: &str, value: impl Serialize) -> Self {
        let value = serde_json::to_value(value).unwrap_or_default();
        self.data.insert(name.to_owned(), value);
        self
    }
}

#[derive(Debug, Clone, Error)]
pub enum AppError {
    #[error("{0}")]
    BadRequest(Refusal),
    #[error("{0}")]
    Unauthorized(Refusal),
    #[error("{0}")]
    Forbidden(Refusal),
    #[error("{0}")]
    NotFound(Refusal),
    #[error("{0}")]
    Conflict(Refusal),
    #[error("{0}")]
    PayloadTooLarge(Refusal),
    #[error("{0}")]
    Unprocessable(Refusal),
    #[error("{0}")]
    TooManyRequests(Refusal),
    #[error("{0}")]
    ServiceUnavailable(Refusal),
    #[error("{detail}")]
    Internal { detail: String },
}

impl AppError {
    pub fn bad_request(code: impl Into<String>) -> Self {
        Self::BadRequest(Refusal::new(code))
    }

    pub fn unauthorized(code: impl Into<String>) -> Self {
        Self::Unauthorized(Refusal::new(code))
    }

    pub fn forbidden(code: impl Into<String>) -> Self {
        Self::Forbidden(Refusal::new(code))
    }

    pub fn not_found(code: impl Into<String>) -> Self {
        Self::NotFound(Refusal::new(code))
    }

    pub fn conflict(code: impl Into<String>) -> Self {
        Self::Conflict(Refusal::new(code))
    }

    pub fn payload_too_large(code: impl Into<String>) -> Self {
        Self::PayloadTooLarge(Refusal::new(code))
    }

    pub fn unprocessable(code: impl Into<String>) -> Self {
        Self::Unprocessable(Refusal::new(code))
    }

    pub fn too_many_requests(code: impl Into<String>) -> Self {
        Self::TooManyRequests(Refusal::new(code))
    }

    pub fn service_unavailable(code: impl Into<String>) -> Self {
        Self::ServiceUnavailable(Refusal::new(code))
    }

    pub fn internal(detail: impl Into<String>) -> Self {
        Self::Internal {
            detail: detail.into(),
        }
    }

    fn refusal_mut(&mut self) -> Option<&mut Refusal> {
        match self {
            Self::BadRequest(refusal)
            | Self::Unauthorized(refusal)
            | Self::Forbidden(refusal)
            | Self::NotFound(refusal)
            | Self::Conflict(refusal)
            | Self::PayloadTooLarge(refusal)
            | Self::Unprocessable(refusal)
            | Self::TooManyRequests(refusal)
            | Self::ServiceUnavailable(refusal) => Some(refusal),
            Self::Internal { .. } => None,
        }
    }

    #[must_use]
    pub fn with(mut self, name: &str, value: impl Serialize) -> Self {
        if let Some(refusal) = self.refusal_mut() {
            *refusal = std::mem::take(refusal).with(name, value);
        }
        self
    }

    pub fn into_refusal(mut self) -> Refusal {
        if let Self::Internal { detail } = &self {
            tracing::error!(detail = %detail, "internal error");
        }
        self.refusal_mut()
            .map_or_else(|| Refusal::new("INTERNAL_SERVER_ERROR"), std::mem::take)
    }

    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::BadRequest(_) => StatusCode::BAD_REQUEST,
            Self::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            Self::Forbidden(_) => StatusCode::FORBIDDEN,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::PayloadTooLarge(_) => StatusCode::PAYLOAD_TOO_LARGE,
            Self::Unprocessable(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::TooManyRequests(_) => StatusCode::TOO_MANY_REQUESTS,
            Self::ServiceUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            Self::Internal { .. } => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

fn is_refusal_code(code: &str) -> bool {
    code.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
        && code
            .bytes()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_')
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::PoolTimedOut => Self::service_unavailable("DATABASE_BUSY"),
            sqlx::Error::RowNotFound => Self::not_found("RECORD_NOT_FOUND"),
            sqlx::Error::Database(db_err) => match db_err.code().as_deref() {
                Some("P4090") if is_refusal_code(db_err.message()) => {
                    Self::conflict(db_err.message())
                }
                Some("23505") => Self::conflict("DUPLICATE_RECORD"),
                Some("23503") => Self::bad_request("INVALID_REFERENCE"),
                Some("22001" | "22021" | "22P05") => Self::bad_request("INVALID_REQUEST"),
                _ => Self::internal(db_err.to_string()),
            },
            other => Self::internal(other.to_string()),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ErrorEnvelope {
    pub status_code: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    pub message: String,
    pub data: Option<Value>,
}

impl ErrorEnvelope {
    pub fn new(status: StatusCode, refusal: Refusal) -> Self {
        Self {
            status_code: status.as_u16(),
            code: Some(refusal.code).filter(|code| !code.is_empty()),
            message: refusal.message,
            data: (!refusal.data.is_empty()).then_some(Value::Object(refusal.data)),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = self.status_code();
        (
            status,
            Json(ErrorEnvelope::new(status, self.into_refusal())),
        )
            .into_response()
    }
}
