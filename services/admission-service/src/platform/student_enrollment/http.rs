use std::time::Duration;

use async_trait::async_trait;
use platform_core::error::AppError;
use reqwest::StatusCode;
use uuid::Uuid;

use super::{EnrollStudentPayload, EnrollStudentResult, StudentEnrollmentPort};
use crate::platform::{normalize_base_url, parse_data_envelope, parse_upstream_error};

pub struct HttpStudentEnrollment {
    http: reqwest::Client,
    base_url: Option<String>,
    timeout: Duration,
}

impl HttpStudentEnrollment {
    pub fn new(http: reqwest::Client, base_url: Option<String>, timeout: Duration) -> Self {
        let normalized = base_url
            .map(|url| normalize_base_url(&url))
            .filter(|url| !url.is_empty());
        Self {
            http,
            base_url: normalized,
            timeout,
        }
    }

    fn require_base_url(&self) -> Result<&str, AppError> {
        self.base_url
            .as_deref()
            .ok_or_else(|| AppError::service_unavailable("STUDENT_SERVICE_URL belum dikonfigurasi"))
    }

    async fn send_authed(
        &self,
        req: reqwest::RequestBuilder,
        path: &str,
        bearer: &str,
    ) -> Result<reqwest::Response, AppError> {
        let resp = req
            .bearer_auth(bearer)
            .timeout(self.timeout)
            .send()
            .await
            .map_err(|err| {
                tracing::error!(path = %path, error = %err, "student-service unreachable");
                AppError::service_unavailable("Layanan siswa sedang tidak dapat dihubungi")
            })?;
        let status = resp.status();
        if status.is_success() {
            return Ok(resp);
        }
        Err(map_student_error(status, resp, path).await)
    }
}

async fn map_student_error(status: StatusCode, resp: reqwest::Response, path: &str) -> AppError {
    if !matches!(
        status,
        StatusCode::BAD_REQUEST
            | StatusCode::FORBIDDEN
            | StatusCode::NOT_FOUND
            | StatusCode::CONFLICT
    ) {
        tracing::error!(path = %path, status = status.as_u16(), "student-service failed");
        return AppError::service_unavailable("Layanan siswa mengembalikan respons gagal");
    }
    let (code, message) = parse_upstream_error(resp, "Permintaan ditolak oleh layanan siswa").await;
    match status {
        StatusCode::BAD_REQUEST => match code {
            Some(err_code) => AppError::bad_request_code(err_code, message),
            None => AppError::bad_request(message),
        },
        StatusCode::FORBIDDEN => AppError::forbidden(message),
        StatusCode::NOT_FOUND => AppError::not_found(message),
        StatusCode::CONFLICT => {
            AppError::conflict(code.as_deref().unwrap_or("ENROLLMENT_CONFLICT"), message)
        }
        _ => AppError::service_unavailable("Layanan siswa mengembalikan respons gagal"),
    }
}

#[async_trait]
impl StudentEnrollmentPort for HttpStudentEnrollment {
    async fn enroll(
        &self,
        input: &EnrollStudentPayload,
        bearer: &str,
    ) -> Result<EnrollStudentResult, AppError> {
        let base_url = self.require_base_url()?;
        let path = "/students/enroll";
        let resp = self
            .send_authed(
                self.http.post(format!("{base_url}{path}")).json(input),
                path,
                bearer,
            )
            .await?;
        parse_data_envelope(resp, path, "layanan siswa").await
    }

    async fn update_nis(&self, student_id: Uuid, nis: &str, bearer: &str) -> Result<(), AppError> {
        let base_url = self.require_base_url()?;
        let path = format!("/students/{student_id}");
        let req = self
            .http
            .patch(format!("{base_url}{path}"))
            .json(&serde_json::json!({ "nis": nis }));
        self.send_authed(req, &path, bearer).await?;
        Ok(())
    }
}
