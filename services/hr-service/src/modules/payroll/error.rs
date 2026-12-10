use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use platform_core::error::AppError;
use serde::Serialize;
use serde::de::DeserializeOwned;
use thiserror::Error;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PayrollUnprocessableEnvelope {
    pub status_code: u16,
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employees: Option<Vec<String>>,
    pub data: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Error)]
pub enum PayrollHttpError {
    #[error(transparent)]
    App(#[from] AppError),
    #[error("{message}")]
    Unprocessable {
        code: String,
        message: String,
        employees: Option<Vec<String>>,
    },
}

impl PayrollHttpError {
    pub fn unprocessable(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Unprocessable {
            code: code.into(),
            message: message.into(),
            employees: None,
        }
    }

    pub fn unprocessable_with_employees(
        code: impl Into<String>,
        message: impl Into<String>,
        employees: Vec<String>,
    ) -> Self {
        Self::Unprocessable {
            code: code.into(),
            message: message.into(),
            employees: Some(employees),
        }
    }

    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::App(err) => err.status_code(),
            Self::Unprocessable { .. } => StatusCode::UNPROCESSABLE_ENTITY,
        }
    }
}

impl From<sqlx::Error> for PayrollHttpError {
    fn from(err: sqlx::Error) -> Self {
        Self::App(AppError::from(err))
    }
}

impl IntoResponse for PayrollHttpError {
    fn into_response(self) -> Response {
        match self {
            Self::App(err) => err.into_response(),
            Self::Unprocessable {
                code,
                message,
                employees,
            } => {
                let status = StatusCode::UNPROCESSABLE_ENTITY;
                let body = PayrollUnprocessableEnvelope {
                    status_code: status.as_u16(),
                    code,
                    message,
                    employees,
                    data: None,
                };
                (status, Json(body)).into_response()
            }
        }
    }
}

pub(super) fn parse_json_body<T: DeserializeOwned>(body: &[u8]) -> Result<T, AppError> {
    serde_json::from_slice(body).map_err(|err| {
        AppError::bad_request_code(
            "INVALID_PAYLOAD",
            format!("Payload JSON tidak valid: {err}"),
        )
    })
}

pub(super) fn parse_uuid_param(raw: &str) -> Result<uuid::Uuid, AppError> {
    uuid::Uuid::parse_str(raw)
        .map_err(|_| AppError::bad_request_code("INVALID_UUID", "Parameter UUID tidak valid"))
}
