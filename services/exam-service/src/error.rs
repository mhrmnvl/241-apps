use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use platform_core::error::{AppError, ErrorEnvelope};
use thiserror::Error;

#[derive(Debug, Clone, Error)]
pub enum ExamError {
    #[error(transparent)]
    Platform(#[from] AppError),
    #[error("{message}")]
    ForbiddenCode { code: &'static str, message: String },
    #[error("{message}")]
    NotFoundCode { code: &'static str, message: String },
    #[error("{message}")]
    Unprocessable {
        code: Option<&'static str>,
        message: String,
    },
    #[error("{message}")]
    PayloadTooLarge {
        code: Option<&'static str>,
        message: String,
    },
    #[error("{message}")]
    TooManyRequests { message: String },
}

impl ExamError {
    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::Platform(AppError::bad_request(message))
    }

    pub fn bad_request_code(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Platform(AppError::bad_request_code(code, message))
    }

    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self::Platform(AppError::unauthorized(message))
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::Platform(AppError::forbidden(message))
    }

    pub fn forbidden_code(code: &'static str, message: impl Into<String>) -> Self {
        Self::ForbiddenCode {
            code,
            message: message.into(),
        }
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::Platform(AppError::not_found(message))
    }

    pub fn not_found_code(code: &'static str, message: impl Into<String>) -> Self {
        Self::NotFoundCode {
            code,
            message: message.into(),
        }
    }

    pub fn conflict(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Platform(AppError::conflict(code, message))
    }

    pub fn unprocessable(message: impl Into<String>) -> Self {
        Self::Unprocessable {
            code: None,
            message: message.into(),
        }
    }

    pub fn unprocessable_code(code: &'static str, message: impl Into<String>) -> Self {
        Self::Unprocessable {
            code: Some(code),
            message: message.into(),
        }
    }

    pub fn payload_too_large(message: impl Into<String>) -> Self {
        Self::PayloadTooLarge {
            code: None,
            message: message.into(),
        }
    }

    pub fn payload_too_large_code(code: &'static str, message: impl Into<String>) -> Self {
        Self::PayloadTooLarge {
            code: Some(code),
            message: message.into(),
        }
    }

    pub fn too_many_requests(message: impl Into<String>) -> Self {
        Self::TooManyRequests {
            message: message.into(),
        }
    }

    pub fn service_unavailable(message: impl Into<String>) -> Self {
        Self::Platform(AppError::service_unavailable(message))
    }

    pub fn internal(detail: impl Into<String>) -> Self {
        Self::Platform(AppError::internal(detail))
    }

    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::Platform(err) => err.status_code(),
            Self::ForbiddenCode { .. } => StatusCode::FORBIDDEN,
            Self::NotFoundCode { .. } => StatusCode::NOT_FOUND,
            Self::Unprocessable { .. } => StatusCode::UNPROCESSABLE_ENTITY,
            Self::PayloadTooLarge { .. } => StatusCode::PAYLOAD_TOO_LARGE,
            Self::TooManyRequests { .. } => StatusCode::TOO_MANY_REQUESTS,
        }
    }
}

impl From<sqlx::Error> for ExamError {
    fn from(err: sqlx::Error) -> Self {
        Self::Platform(AppError::from(err))
    }
}

fn envelope_response(status: StatusCode, code: Option<&'static str>, message: String) -> Response {
    let body = ErrorEnvelope {
        status_code: status.as_u16(),
        code: code.map(str::to_owned),
        message,
        error: None,
        data: None,
    };
    (status, Json(body)).into_response()
}

impl IntoResponse for ExamError {
    fn into_response(self) -> Response {
        match self {
            Self::Platform(err) => err.into_response(),
            Self::ForbiddenCode { code, message } => {
                envelope_response(StatusCode::FORBIDDEN, Some(code), message)
            }
            Self::NotFoundCode { code, message } => {
                envelope_response(StatusCode::NOT_FOUND, Some(code), message)
            }
            Self::Unprocessable { code, message } => {
                envelope_response(StatusCode::UNPROCESSABLE_ENTITY, code, message)
            }
            Self::PayloadTooLarge { code, message } => {
                envelope_response(StatusCode::PAYLOAD_TOO_LARGE, code, message)
            }
            Self::TooManyRequests { message } => {
                envelope_response(StatusCode::TOO_MANY_REQUESTS, None, message)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use axum::body::to_bytes;
    use serde_json::{Value, json};

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn to_status_json(
        err: ExamError,
    ) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
        let resp = err.into_response();
        let status = resp.status();
        let bytes = to_bytes(resp.into_body(), usize::MAX).await?;
        let body: Value = serde_json::from_slice(&bytes)?;
        Ok((status, body))
    }

    #[tokio::test]
    async fn renders_400_403_404_409_envelopes() -> TestResult {
        let (s, b) = to_status_json(ExamError::bad_request_code(
            "REASON_REQUIRED",
            "Alasan wajib diisi",
        ))
        .await?;
        assert_eq!(s, StatusCode::BAD_REQUEST);
        assert_eq!(
            b,
            json!({"statusCode": 400, "code": "REASON_REQUIRED", "message": "Alasan wajib diisi", "data": null})
        );

        let (s, b) = to_status_json(ExamError::forbidden_code(
            "WEB_NOT_ALLOWED",
            "Ujian ini tidak mengizinkan web",
        ))
        .await?;
        assert_eq!(s, StatusCode::FORBIDDEN);
        assert_eq!(
            b,
            json!({"statusCode": 403, "code": "WEB_NOT_ALLOWED", "message": "Ujian ini tidak mengizinkan web", "data": null})
        );

        let (s, b) = to_status_json(ExamError::not_found_code(
            "SESSION_LOST",
            "Sesi ujian tidak ditemukan",
        ))
        .await?;
        assert_eq!(s, StatusCode::NOT_FOUND);
        assert_eq!(
            b,
            json!({"statusCode": 404, "code": "SESSION_LOST", "message": "Sesi ujian tidak ditemukan", "data": null})
        );

        let (s, b) = to_status_json(ExamError::conflict("TIME_UP", "Waktu ujian habis")).await?;
        assert_eq!(s, StatusCode::CONFLICT);
        assert_eq!(
            b,
            json!({"statusCode": 409, "code": "TIME_UP", "message": "Waktu ujian habis", "data": null})
        );
        Ok(())
    }

    #[tokio::test]
    async fn renders_413_422_429_envelopes() -> TestResult {
        let (s, b) =
            to_status_json(ExamError::payload_too_large("Ukuran berkas maksimal 10 MB")).await?;
        assert_eq!(s, StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(
            b,
            json!({"statusCode": 413, "message": "Ukuran berkas maksimal 10 MB", "data": null})
        );

        let (s, b) = to_status_json(ExamError::unprocessable_code(
            "PRESET_LOCKED",
            "Preset terkunci",
        ))
        .await?;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            b,
            json!({"statusCode": 422, "code": "PRESET_LOCKED", "message": "Preset terkunci", "data": null})
        );

        let (s, b) = to_status_json(ExamError::unprocessable("Tidak valid")).await?;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            b,
            json!({"statusCode": 422, "message": "Tidak valid", "data": null})
        );

        let (s, b) = to_status_json(ExamError::too_many_requests(
            "Terlalu banyak percobaan. Coba lagi beberapa menit lagi",
        ))
        .await?;
        assert_eq!(s, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(
            b,
            json!({
                "statusCode": 429,
                "message": "Terlalu banyak percobaan. Coba lagi beberapa menit lagi",
                "data": null
            })
        );
        Ok(())
    }

    #[test]
    fn converts_sqlx_row_not_found_to_404() {
        let err = ExamError::from(sqlx::Error::RowNotFound);
        assert_eq!(err.status_code(), StatusCode::NOT_FOUND);
    }
}
