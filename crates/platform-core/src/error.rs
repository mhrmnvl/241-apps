use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use thiserror::Error;
use utoipa::ToSchema;

#[derive(Debug, Clone, Error)]
pub enum AppError {
    #[error("{message}")]
    BadRequest {
        code: Option<String>,
        message: String,
    },
    #[error("{message}")]
    Unauthorized { message: String },
    #[error("{message}")]
    TooManyRequests {
        code: Option<String>,
        message: String,
    },
    #[error("{message}")]
    Forbidden {
        code: Option<String>,
        message: String,
    },
    #[error("{message}")]
    NotFound {
        code: Option<String>,
        message: String,
    },
    #[error("{message}")]
    Conflict {
        code: Option<String>,
        message: String,
    },
    #[error("{message}")]
    ServiceUnavailable { message: String },
    #[error("{detail}")]
    Internal { detail: String },
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ErrorEnvelope {
    pub status_code: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub data: Option<serde_json::Value>,
}

impl AppError {
    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::BadRequest {
            code: None,
            message: message.into(),
        }
    }

    pub fn bad_request_code(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::BadRequest {
            code: Some(code.into()),
            message: message.into(),
        }
    }

    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self::Unauthorized {
            message: message.into(),
        }
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::Forbidden {
            code: None,
            message: message.into(),
        }
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::NotFound {
            code: None,
            message: message.into(),
        }
    }

    pub fn not_found_code(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::NotFound {
            code: Some(code.into()),
            message: message.into(),
        }
    }

    pub fn conflict(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Conflict {
            code: Some(code.into()),
            message: message.into(),
        }
    }

    pub fn service_unavailable(message: impl Into<String>) -> Self {
        Self::ServiceUnavailable {
            message: message.into(),
        }
    }

    pub fn internal(detail: impl Into<String>) -> Self {
        Self::Internal {
            detail: detail.into(),
        }
    }

    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::BadRequest { .. } => StatusCode::BAD_REQUEST,
            Self::Unauthorized { .. } => StatusCode::UNAUTHORIZED,
            Self::Forbidden { .. } => StatusCode::FORBIDDEN,
            Self::TooManyRequests { .. } => StatusCode::TOO_MANY_REQUESTS,
            Self::NotFound { .. } => StatusCode::NOT_FOUND,
            Self::Conflict { .. } => StatusCode::CONFLICT,
            Self::ServiceUnavailable { .. } => StatusCode::SERVICE_UNAVAILABLE,
            Self::Internal { .. } => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::PoolTimedOut => {
                Self::service_unavailable("Server sedang sibuk, coba lagi sebentar.")
            }
            sqlx::Error::RowNotFound => Self::not_found("Data tidak ditemukan"),
            sqlx::Error::Database(db_err) => match db_err.code().as_deref() {
                Some("23505") => Self::conflict("DUPLICATE_RECORD", "Data sudah terdaftar"),
                Some("23503") => {
                    Self::bad_request_code("INVALID_REFERENCE", "Referensi data tidak valid")
                }
                _ => Self::internal(db_err.to_string()),
            },
            other => Self::internal(other.to_string()),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = self.status_code();
        match self {
            Self::Internal { detail } => {
                tracing::error!(status_code = status.as_u16(), detail = %detail, "internal error");
                let body = ErrorEnvelope {
                    status_code: status.as_u16(),
                    code: None,
                    message: "Internal server error".to_owned(),
                    error: Some("Internal Server Error".to_owned()),
                    data: None,
                };
                (status, Json(body)).into_response()
            }
            Self::BadRequest { code, message }
            | Self::Forbidden { code, message }
            | Self::NotFound { code, message }
            | Self::Conflict { code, message }
            | Self::TooManyRequests { code, message } => {
                let body = ErrorEnvelope {
                    status_code: status.as_u16(),
                    code,
                    message,
                    error: None,
                    data: None,
                };
                (status, Json(body)).into_response()
            }
            Self::Unauthorized { message } | Self::ServiceUnavailable { message } => {
                let body = ErrorEnvelope {
                    status_code: status.as_u16(),
                    code: None,
                    message,
                    error: None,
                    data: None,
                };
                (status, Json(body)).into_response()
            }
        }
    }
}
