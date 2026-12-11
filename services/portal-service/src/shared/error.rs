use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use platform_core::error::AppError;
use serde::Serialize;
use serde_json::Value;
use thiserror::Error;
use utoipa::ToSchema;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FileUsageReference {
    pub label: String,
    pub is_public: bool,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UnprocessableEnvelope {
    pub status_code: u16,
    pub code: String,
    pub message: String,
    pub missing_fields: Vec<String>,
    pub data: Option<Value>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FileInUseConflictEnvelope {
    pub status_code: u16,
    pub code: String,
    pub message: String,
    pub references: Vec<FileUsageReference>,
    pub data: Option<Value>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CategoryInUseConflictEnvelope {
    pub status_code: u16,
    pub code: String,
    pub message: String,
    pub count: i64,
    pub sample_titles: Vec<String>,
    pub data: Option<Value>,
}

#[derive(Debug, Clone, Error)]
pub enum PortalHttpError {
    #[error(transparent)]
    App(#[from] AppError),
    #[error("{message}")]
    Unprocessable {
        code: String,
        message: String,
        missing_fields: Vec<String>,
    },
    #[error("{message}")]
    FileInUse {
        message: String,
        references: Vec<FileUsageReference>,
    },
    #[error("{message}")]
    CategoryInUse {
        message: String,
        count: i64,
        sample_titles: Vec<String>,
    },
}

impl PortalHttpError {
    pub fn unprocessable(
        code: impl Into<String>,
        message: impl Into<String>,
        missing_fields: Vec<String>,
    ) -> Self {
        Self::Unprocessable {
            code: code.into(),
            message: message.into(),
            missing_fields,
        }
    }

    pub fn file_in_use(message: impl Into<String>, references: Vec<FileUsageReference>) -> Self {
        Self::FileInUse {
            message: message.into(),
            references,
        }
    }

    pub fn category_in_use(
        message: impl Into<String>,
        count: i64,
        sample_titles: Vec<String>,
    ) -> Self {
        Self::CategoryInUse {
            message: message.into(),
            count,
            sample_titles,
        }
    }

    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::App(err) => err.status_code(),
            Self::Unprocessable { .. } => StatusCode::UNPROCESSABLE_ENTITY,
            Self::FileInUse { .. } | Self::CategoryInUse { .. } => StatusCode::CONFLICT,
        }
    }
}

impl From<sqlx::Error> for PortalHttpError {
    fn from(err: sqlx::Error) -> Self {
        Self::App(AppError::from(err))
    }
}

impl IntoResponse for PortalHttpError {
    fn into_response(self) -> Response {
        let status = self.status_code();
        match self {
            Self::App(err) => err.into_response(),
            Self::Unprocessable {
                code,
                message,
                missing_fields,
            } => (
                status,
                Json(UnprocessableEnvelope {
                    status_code: status.as_u16(),
                    code,
                    message,
                    missing_fields,
                    data: None,
                }),
            )
                .into_response(),
            Self::FileInUse {
                message,
                references,
            } => (
                status,
                Json(FileInUseConflictEnvelope {
                    status_code: status.as_u16(),
                    code: "FILE_IN_USE".to_owned(),
                    message,
                    references,
                    data: None,
                }),
            )
                .into_response(),
            Self::CategoryInUse {
                message,
                count,
                sample_titles,
            } => (
                status,
                Json(CategoryInUseConflictEnvelope {
                    status_code: status.as_u16(),
                    code: "CATEGORY_IN_USE".to_owned(),
                    message,
                    count,
                    sample_titles,
                    data: None,
                }),
            )
                .into_response(),
        }
    }
}
