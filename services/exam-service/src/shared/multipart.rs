use std::collections::HashMap;

use axum::extract::Multipart;
use axum::extract::multipart::{Field, MultipartError};
use axum::http::StatusCode;

use crate::error::ExamError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadedFilePart {
    pub file_name: String,
    pub bytes: Vec<u8>,
}

fn map_multipart_err(err: &MultipartError, too_large_message: &str) -> ExamError {
    if err.status() == StatusCode::PAYLOAD_TOO_LARGE {
        return ExamError::payload_too_large(too_large_message);
    }
    ExamError::bad_request_code(
        "INVALID_MULTIPART",
        format!("Gagal membaca data multipart: {err}"),
    )
}

async fn read_file_field(
    field: Field<'_>,
    max_bytes: usize,
    too_large_message: &str,
) -> Result<UploadedFilePart, ExamError> {
    let file_name = field
        .file_name()
        .filter(|name| !name.trim().is_empty())
        .unwrap_or("upload")
        .to_owned();
    let bytes = field
        .bytes()
        .await
        .map_err(|err| map_multipart_err(&err, too_large_message))?
        .to_vec();
    if bytes.len() > max_bytes {
        return Err(ExamError::payload_too_large(too_large_message));
    }
    Ok(UploadedFilePart { file_name, bytes })
}

pub async fn extract_single_file(
    multipart: Multipart,
    max_bytes: usize,
    too_large_message: &str,
    missing_message: &str,
) -> Result<UploadedFilePart, ExamError> {
    let (file, _) =
        extract_file_and_fields(multipart, max_bytes, too_large_message, missing_message).await?;
    Ok(file)
}

pub async fn extract_file_and_fields(
    mut multipart: Multipart,
    max_bytes: usize,
    too_large_message: &str,
    missing_message: &str,
) -> Result<(UploadedFilePart, HashMap<String, String>), ExamError> {
    let mut file_part: Option<UploadedFilePart> = None;
    let mut fields = HashMap::new();
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|err| map_multipart_err(&err, too_large_message))?
    {
        let Some(name) = field.name().map(str::to_owned) else {
            continue;
        };
        if name == "file" {
            if file_part.is_some() {
                return Err(ExamError::bad_request_code(
                    "INVALID_MULTIPART",
                    "Hanya satu berkas yang diizinkan per unggahan",
                ));
            }
            file_part = Some(read_file_field(field, max_bytes, too_large_message).await?);
        } else {
            let value = field
                .text()
                .await
                .map_err(|err| map_multipart_err(&err, too_large_message))?;
            fields.insert(name, value);
        }
    }
    let file = file_part.ok_or_else(|| ExamError::bad_request(missing_message))?;
    Ok((file, fields))
}

#[cfg(test)]
mod tests {
    use axum::Router;
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode, header};
    use axum::routing::post;
    use serde_json::{Value, json};
    use tower::ServiceExt;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn build_multipart_body(boundary: &str, parts: &[(&str, Option<&str>, &[u8])]) -> Vec<u8> {
        let mut out = Vec::new();
        for (name, filename, data) in parts {
            out.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
            if let Some(fname) = filename {
                out.extend_from_slice(
                    format!("Content-Disposition: form-data; name=\"{name}\"; filename=\"{fname}\"\r\n\r\n")
                        .as_bytes(),
                );
            } else {
                out.extend_from_slice(
                    format!("Content-Disposition: form-data; name=\"{name}\"\r\n\r\n").as_bytes(),
                );
            }
            out.extend_from_slice(data);
            out.extend_from_slice(b"\r\n");
        }
        out.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
        out
    }

    async fn upload_handler(multipart: Multipart) -> Result<axum::Json<Value>, ExamError> {
        let (file, fields) = extract_file_and_fields(
            multipart,
            8,
            "Ukuran berkas maksimal 1 MB",
            "Berkas wajib dilampirkan",
        )
        .await?;
        Ok(axum::Json(json!({
            "fileName": file.file_name,
            "size": file.bytes.len(),
            "packageId": fields.get("packageId"),
        })))
    }

    async fn send(
        parts: &[(&str, Option<&str>, &[u8])],
    ) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
        let app = Router::new().route("/upload", post(upload_handler));
        let boundary = "BOUNDARY123";
        let body = build_multipart_body(boundary, parts);
        let req = Request::builder()
            .method("POST")
            .uri("/upload")
            .header(
                header::CONTENT_TYPE,
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(Body::from(body))?;
        let resp = app.oneshot(req).await?;
        let status = resp.status();
        let raw = to_bytes(resp.into_body(), usize::MAX).await?;
        Ok((status, serde_json::from_slice(&raw)?))
    }

    #[tokio::test]
    async fn extracts_file_and_fields_and_enforces_limits() -> TestResult {
        let (status, body) = send(&[
            ("packageId", None, b"pkg-1"),
            ("file", Some("soal.png"), b"1234"),
        ])
        .await?;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["fileName"], "soal.png");
        assert_eq!(body["size"], 4);
        assert_eq!(body["packageId"], "pkg-1");

        let (status, body) = send(&[("packageId", None, b"pkg-1")]).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["message"], "Berkas wajib dilampirkan");

        let (status, body) = send(&[("file", Some("big.png"), b"0123456789")]).await?;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(body["message"], "Ukuran berkas maksimal 1 MB");

        let (status, _) = send(&[
            ("file", Some("a.png"), b"12"),
            ("file", Some("b.png"), b"34"),
        ])
        .await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        Ok(())
    }
}
