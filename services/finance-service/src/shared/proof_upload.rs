use axum::Json;
use axum::extract::multipart::MultipartRejection;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::multipart::MultipartFailure;
use uuid::Uuid;

pub const MAX_PROOF_BYTES: usize = 5 * 1024 * 1024;
const MAX_FILENAME_LEN: usize = 255;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedProof {
    pub original_name: String,
    pub mime_type: &'static str,
    pub extension: &'static str,
    pub size_bytes: usize,
    pub bytes: Vec<u8>,
}

#[derive(Debug)]
pub enum ProofUploadError {
    PayloadTooLarge(String),
    App(AppError),
}

impl ProofUploadError {
    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::PayloadTooLarge(_) => StatusCode::PAYLOAD_TOO_LARGE,
            Self::App(err) => err.status_code(),
        }
    }
}

impl From<AppError> for ProofUploadError {
    fn from(value: AppError) -> Self {
        Self::App(value)
    }
}

impl IntoResponse for ProofUploadError {
    fn into_response(self) -> Response {
        match self {
            Self::PayloadTooLarge(message) => payload_too_large_response(message),
            Self::App(err) => err.into_response(),
        }
    }
}

pub fn payload_too_large_response(message: impl Into<String>) -> Response {
    let status = StatusCode::PAYLOAD_TOO_LARGE;
    let body = ErrorEnvelope {
        status_code: status.as_u16(),
        code: Some("PAYLOAD_TOO_LARGE".to_owned()),
        message: message.into(),
        error: None,
        data: None,
    };
    (status, Json(body)).into_response()
}

pub fn validate_proof_upload(
    original_name: &str,
    bytes: Vec<u8>,
) -> Result<ValidatedProof, ProofUploadError> {
    if bytes.is_empty() {
        return Err(ProofUploadError::App(AppError::bad_request_code(
            "INVALID_PROOF_FILE",
            "Berkas bukti wajib dilampirkan",
        )));
    }
    if bytes.len() > MAX_PROOF_BYTES {
        return Err(ProofUploadError::PayloadTooLarge(
            "Ukuran berkas bukti maksimal 5 MB".to_owned(),
        ));
    }
    let (mime_type, extension) = detect_proof_magic(&bytes).ok_or_else(|| {
        ProofUploadError::App(AppError::bad_request_code(
            "INVALID_PROOF_FILE",
            "Berkas bukti harus PDF, JPG, atau PNG",
        ))
    })?;
    let sanitized = sanitize_filename(original_name, extension);
    let size_bytes = bytes.len();
    Ok(ValidatedProof {
        original_name: sanitized,
        mime_type,
        extension,
        size_bytes,
        bytes,
    })
}

pub fn build_proof_storage_key(id: Uuid) -> String {
    format!("finance/proofs/{id}")
}

fn detect_proof_magic(bytes: &[u8]) -> Option<(&'static str, &'static str)> {
    if bytes.starts_with(b"%PDF-") {
        return Some(("application/pdf", "pdf"));
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some(("image/jpeg", "jpg"));
    }
    if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47]) {
        return Some(("image/png", "png"));
    }
    None
}

fn sanitize_filename(raw: &str, extension: &str) -> String {
    let leaf = raw.rsplit(['/', '\\']).next().unwrap_or("").trim();
    let mut cleaned: String = leaf
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_' | ' ') {
                ch
            } else {
                '_'
            }
        })
        .collect();
    while cleaned.contains("..") {
        cleaned = cleaned.replace("..", ".");
    }
    let trimmed = cleaned.trim().trim_matches(['.', '_', '-']).trim();
    if trimmed.is_empty() {
        return format!("proof.{extension}");
    }
    if trimmed.len() <= MAX_FILENAME_LEN {
        return trimmed.to_owned();
    }
    let suffix = format!(".{extension}");
    let stem = match trimmed.rsplit_once('.') {
        Some((head, ext)) if ext.eq_ignore_ascii_case(extension) => head,
        _ => trimmed,
    };
    let max_stem = MAX_FILENAME_LEN.saturating_sub(suffix.len());
    let cut = stem.get(..max_stem).unwrap_or(stem);
    let clean_stem = cut.trim_end_matches(['.', '_', '-', ' ']);
    if clean_stem.is_empty() {
        return format!("proof{suffix}");
    }
    format!("{clean_stem}{suffix}")
}

pub(crate) fn upload_error(failure: impl Into<MultipartFailure>) -> ProofUploadError {
    match failure.into() {
        MultipartFailure::TooLarge => {
            ProofUploadError::PayloadTooLarge("Ukuran berkas bukti maksimal 5 MB".to_owned())
        }
        MultipartFailure::Invalid(err) => ProofUploadError::App(AppError::bad_request_code(
            "INVALID_PROOF_FILE",
            format!("Gagal membaca data multipart: {err}"),
        )),
        MultipartFailure::Missing => ProofUploadError::App(AppError::bad_request_code(
            "INVALID_PROOF_FILE",
            "Berkas bukti wajib dilampirkan",
        )),
        MultipartFailure::Duplicate => ProofUploadError::App(AppError::bad_request_code(
            "INVALID_PROOF_FILE",
            "Hanya satu berkas bukti yang diizinkan",
        )),
    }
}

pub(crate) fn rejection_error(err: &MultipartRejection) -> ProofUploadError {
    if err.status() == StatusCode::PAYLOAD_TOO_LARGE {
        return ProofUploadError::PayloadTooLarge("Ukuran berkas bukti maksimal 5 MB".to_owned());
    }
    ProofUploadError::App(AppError::bad_request_code(
        "INVALID_PROOF_FILE",
        format!("Data multipart tidak valid: {err}"),
    ))
}

#[cfg(test)]
mod tests {
    use axum::body::to_bytes;
    use serde_json::Value;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn error_response(
        err: ProofUploadError,
    ) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
        let resp = err.into_response();
        let status = resp.status();
        let raw = to_bytes(resp.into_body(), usize::MAX).await?;
        let json: Value = serde_json::from_slice(&raw)?;
        Ok((status, json))
    }

    #[test]
    fn accepts_pdf_jpg_and_png_and_builds_storage_key() -> TestResult {
        let pdf = validate_proof_upload("kwitansi.pdf", b"%PDF-1.7\nbody".to_vec())
            .map_err(|_| "pdf should pass")?;
        assert_eq!(pdf.mime_type, "application/pdf");
        assert_eq!(pdf.extension, "pdf");
        assert_eq!(pdf.original_name, "kwitansi.pdf");

        let jpg = validate_proof_upload("struk.jpg", vec![0xFF, 0xD8, 0xFF, 0xE0])
            .map_err(|_| "jpg should pass")?;
        assert_eq!(jpg.mime_type, "image/jpeg");
        assert_eq!(jpg.extension, "jpg");

        let png = validate_proof_upload("bukti.png", vec![0x89, 0x50, 0x4E, 0x47, 0x0D])
            .map_err(|_| "png should pass")?;
        assert_eq!(png.mime_type, "image/png");
        assert_eq!(png.extension, "png");

        let id = Uuid::nil();
        assert_eq!(build_proof_storage_key(id), format!("finance/proofs/{id}"));
        Ok(())
    }

    #[tokio::test]
    async fn rejects_webp_docx_html_empty_and_oversized_files() -> TestResult {
        let cases: &[(&str, Vec<u8>)] = &[
            ("img.webp", b"RIFF\x24\x00\x00\x00WEBPVP8 ".to_vec()),
            (
                "doc.docx",
                b"PK\x03\x04[Content_Types].xmlword/document.xmlPK\x05\x06".to_vec(),
            ),
            (
                "xss.html",
                b"<html><script>alert(1)</script></html>".to_vec(),
            ),
            ("empty.pdf", Vec::new()),
        ];
        for (name, bytes) in cases {
            let err = validate_proof_upload(name, bytes.clone())
                .err()
                .ok_or("expected rejection")?;
            let (status, body) = error_response(err).await?;
            assert_eq!(status, StatusCode::BAD_REQUEST);
            assert_eq!(body["code"], "INVALID_PROOF_FILE");
        }

        let mut oversized = b"%PDF-1.7\n".to_vec();
        oversized.resize(MAX_PROOF_BYTES + 1, 0);
        let err = validate_proof_upload("huge.pdf", oversized)
            .err()
            .ok_or("expected 413 rejection")?;
        let (status, body) = error_response(err).await?;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(body["statusCode"], 413);
        Ok(())
    }

    #[test]
    fn sanitizes_traversal_and_control_characters_in_filename() -> TestResult {
        let jpg = vec![0xFF, 0xD8, 0xFF, 0xE0];
        let unix = validate_proof_upload("../../etc/passwd.jpg", jpg.clone())
            .map_err(|_| "unix path should sanitize")?;
        assert_eq!(unix.original_name, "passwd.jpg");
        assert!(!unix.original_name.contains(".."));
        assert!(!unix.original_name.contains('/'));

        let win = validate_proof_upload("C:\\fakepath\\..\\secret\r\n.jpg", jpg.clone())
            .map_err(|_| "win path should sanitize")?;
        assert!(!win.original_name.contains('\\'));
        assert!(!win.original_name.contains(".."));
        assert!(!win.original_name.contains('\r'));
        assert!(!win.original_name.contains('\n'));

        let long_name = format!("{}.pdf", "a".repeat(280));
        let long = validate_proof_upload(&long_name, b"%PDF-1.7\n".to_vec())
            .map_err(|_| "long name should truncate")?;
        assert!(long.original_name.len() <= 255);
        assert!(
            std::path::Path::new(&long.original_name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"))
        );
        Ok(())
    }
}
