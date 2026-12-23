use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::storage::upload_guard::{file_too_large, invalid_file_type};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::upload_magic::{EXAM_IMAGE_MAX_BYTES, ImageMime, detect_image_type};

const MAX_ORIGINAL_NAME_LEN: usize = 255;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamFileRecord {
    pub id: Uuid,
    pub storage_key: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub original_name: String,
    pub uploaded_by_id: Uuid,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExamFileDto {
    pub id: Uuid,
    pub mime_type: String,
    pub size_bytes: i32,
}

impl From<ExamFileRecord> for ExamFileDto {
    fn from(value: ExamFileRecord) -> Self {
        Self {
            id: value.id,
            mime_type: value.mime_type,
            size_bytes: value.size_bytes,
        }
    }
}

#[derive(Debug, ToSchema)]
pub struct ExamFileUploadForm {
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ValidatedExamImage {
    pub mime: ImageMime,
    pub size_bytes: i32,
    pub original_name: String,
}

pub(super) fn build_exam_image_storage_key(file_id: Uuid) -> String {
    format!("exam/questions/{file_id}")
}

pub(super) fn normalize_original_name(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "upload".to_owned();
    }
    trimmed.chars().take(MAX_ORIGINAL_NAME_LEN).collect()
}

pub(crate) fn check_exam_image(bytes: &[u8]) -> Result<ImageMime, AppError> {
    if bytes.len() > EXAM_IMAGE_MAX_BYTES {
        return Err(file_too_large(EXAM_IMAGE_MAX_BYTES));
    }
    detect_image_type(bytes).ok_or_else(|| invalid_file_type(&["JPG", "PNG", "WebP"]))
}

pub(super) fn validate_exam_image(
    bytes: &[u8],
    original_name: &str,
) -> Result<ValidatedExamImage, AppError> {
    let mime = check_exam_image(bytes)?;
    let size_bytes =
        i32::try_from(bytes.len()).map_err(|_| file_too_large(EXAM_IMAGE_MAX_BYTES))?;
    Ok(ValidatedExamImage {
        mime,
        size_bytes,
        original_name: normalize_original_name(original_name),
    })
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use uuid::Uuid;

    use super::*;

    #[test]
    fn validates_png_jpeg_and_webp_and_builds_storage_key() -> Result<(), AppError> {
        let png = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00];
        let v = validate_exam_image(&png, "foto.jpg")?;
        assert_eq!(v.mime, ImageMime::Png);
        assert_eq!(v.size_bytes, 9);
        assert_eq!(v.original_name, "foto.jpg");

        let jpg = [0xFF, 0xD8, 0xFF, 0xE0, 0x00];
        assert_eq!(validate_exam_image(&jpg, "a.jpeg")?.mime, ImageMime::Jpeg);

        let webp = b"RIFF\x24\x00\x00\x00WEBPVP8 ";
        assert_eq!(validate_exam_image(webp, "a.webp")?.mime, ImageMime::Webp);

        let id = Uuid::nil();
        assert_eq!(
            build_exam_image_storage_key(id),
            format!("exam/questions/{id}")
        );
        Ok(())
    }

    #[test]
    fn rejects_disguised_pdf_and_empty_bytes() {
        let pdf_err = validate_exam_image(b"%PDF-1.7\n1 0 obj", "kunci.png")
            .err()
            .map(|e| (e.status_code(), e.to_string()));
        assert_eq!(
            pdf_err,
            Some((
                StatusCode::BAD_REQUEST,
                "Gambar harus JPG, PNG, atau WebP".to_owned()
            ))
        );

        let empty_err = validate_exam_image(&[], "empty.png")
            .err()
            .map(|e| e.status_code());
        assert_eq!(empty_err, Some(StatusCode::BAD_REQUEST));
    }

    #[test]
    fn enforces_2_mib_limit_and_normalizes_original_name() -> Result<(), AppError> {
        let mut exact = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
        exact.resize(EXAM_IMAGE_MAX_BYTES, 0);
        let ok = validate_exam_image(&exact, "   ")?;
        assert_eq!(ok.size_bytes, 2 * 1024 * 1024);
        assert_eq!(ok.original_name, "upload");

        exact.push(0);
        let over = validate_exam_image(&exact, "big.png")
            .err()
            .map(|e| (e.status_code(), e.to_string()));
        assert_eq!(
            over,
            Some((
                StatusCode::PAYLOAD_TOO_LARGE,
                "Ukuran gambar maksimal 2 MB".to_owned()
            ))
        );

        let long_name = "a".repeat(300);
        assert_eq!(normalize_original_name(&long_name).chars().count(), 255);
        Ok(())
    }
}
