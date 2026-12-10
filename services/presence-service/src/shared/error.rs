use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use chrono::NaiveDate;
use platform_core::error::AppError;
use serde::Serialize;
use thiserror::Error;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct IncompleteRecordDto {
    pub user_id: Uuid,
    pub display_name: Option<String>,
    pub date: NaiveDate,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PresenceUnprocessableEnvelope {
    pub status_code: u16,
    pub code: String,
    pub message: String,
    pub data: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PeriodIncompleteEnvelope {
    pub status_code: u16,
    pub code: String,
    pub message: String,
    pub incomplete: Vec<IncompleteRecordDto>,
    pub total: i64,
    pub data: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Error)]
pub enum PresenceHttpError {
    #[error(transparent)]
    App(#[from] AppError),
    #[error("{message}")]
    Unprocessable { code: String, message: String },
    #[error("{message}")]
    PeriodIncomplete {
        message: String,
        incomplete: Vec<IncompleteRecordDto>,
        total: i64,
    },
}

impl PresenceHttpError {
    pub fn unprocessable(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Unprocessable {
            code: code.into(),
            message: message.into(),
        }
    }

    pub fn period_incomplete(
        message: impl Into<String>,
        incomplete: Vec<IncompleteRecordDto>,
        total: i64,
    ) -> Self {
        Self::PeriodIncomplete {
            message: message.into(),
            incomplete,
            total,
        }
    }

    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::App(err) => err.status_code(),
            Self::Unprocessable { .. } => StatusCode::UNPROCESSABLE_ENTITY,
            Self::PeriodIncomplete { .. } => StatusCode::CONFLICT,
        }
    }
}

impl From<sqlx::Error> for PresenceHttpError {
    fn from(err: sqlx::Error) -> Self {
        Self::App(AppError::from(err))
    }
}

impl IntoResponse for PresenceHttpError {
    fn into_response(self) -> Response {
        match self {
            Self::App(err) => err.into_response(),
            Self::Unprocessable { code, message } => {
                let status = StatusCode::UNPROCESSABLE_ENTITY;
                let body = PresenceUnprocessableEnvelope {
                    status_code: status.as_u16(),
                    code,
                    message,
                    data: None,
                };
                (status, Json(body)).into_response()
            }
            Self::PeriodIncomplete {
                message,
                incomplete,
                total,
            } => {
                let status = StatusCode::CONFLICT;
                let body = PeriodIncompleteEnvelope {
                    status_code: status.as_u16(),
                    code: "INCOMPLETE_RECORDS".to_owned(),
                    message,
                    incomplete,
                    total,
                    data: None,
                };
                (status, Json(body)).into_response()
            }
        }
    }
}
