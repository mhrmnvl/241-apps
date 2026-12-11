use std::collections::HashMap;

use axum::extract::Multipart;
use axum::extract::multipart::{Field, MultipartError, MultipartRejection};
use axum::http::StatusCode;
use platform_core::error::AppError;
use platform_core::storage::{UploadPolicy, ValidatedUpload, validate_upload};

use crate::shared::image_header::{ImageDimensions, parse_image_dimensions};

pub const MAX_UPLOAD_BYTES: usize = 5 * 1024 * 1024;
const PNG_SIGNATURE: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadedFile {
    pub original_name: String,
    pub mime_type: &'static str,
    pub extension: &'static str,
    pub size_bytes: usize,
    pub bytes: Vec<u8>,
    pub dimensions: Option<ImageDimensions>,
}

fn map_multipart_err(err: &MultipartError) -> AppError {
    if err.status() == StatusCode::PAYLOAD_TOO_LARGE {
        return AppError::bad_request_code(
            "FILE_TOO_LARGE",
            "Ukuran berkas melebihi batas maksimal 5 MB",
        );
    }
    AppError::bad_request_code(
        "INVALID_MULTIPART",
        format!("Gagal membaca data multipart: {err}"),
    )
}

async fn read_file_field(field: Field<'_>) -> Result<(String, Vec<u8>), AppError> {
    let file_name = field
        .file_name()
        .filter(|name| !name.trim().is_empty())
        .unwrap_or("upload")
        .to_owned();
    let bytes = field
        .bytes()
        .await
        .map_err(|err| map_multipart_err(&err))?
        .to_vec();
    Ok((file_name, bytes))
}

#[derive(Debug, Default)]
pub struct MultipartParts {
    pub fields: HashMap<String, String>,
    pub file: Option<(String, Vec<u8>)>,
}

pub fn map_multipart_rejection(err: &MultipartRejection) -> AppError {
    if err.status() == StatusCode::PAYLOAD_TOO_LARGE {
        return AppError::bad_request_code(
            "FILE_TOO_LARGE",
            "Ukuran berkas melebihi batas maksimal 5 MB",
        );
    }
    AppError::bad_request_code(
        "INVALID_MULTIPART",
        format!("Data multipart tidak valid: {err}"),
    )
}

pub async fn extract_multipart_parts(mut multipart: Multipart) -> Result<MultipartParts, AppError> {
    let mut parts = MultipartParts::default();
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|err| map_multipart_err(&err))?
    {
        let Some(name) = field.name().map(str::to_owned) else {
            continue;
        };
        if name == "file" {
            if parts.file.is_some() {
                return Err(AppError::bad_request_code(
                    "INVALID_MULTIPART",
                    "Hanya satu berkas yang diizinkan per unggahan",
                ));
            }
            parts.file = Some(read_file_field(field).await?);
        } else {
            let text = field.text().await.map_err(|err| map_multipart_err(&err))?;
            parts.fields.insert(name, text);
        }
    }
    Ok(parts)
}

pub async fn extract_multipart_file(multipart: Multipart) -> Result<(String, Vec<u8>), AppError> {
    extract_multipart_parts(multipart)
        .await?
        .file
        .ok_or_else(|| AppError::bad_request_code("EMPTY_FILE", "Berkas unggahan wajib diisi"))
}

fn into_uploaded_file(
    validated: ValidatedUpload,
    dimensions: Option<ImageDimensions>,
) -> UploadedFile {
    let size_bytes = validated.bytes.len();
    UploadedFile {
        original_name: validated.original_name,
        mime_type: validated.mime_type,
        extension: validated.extension,
        size_bytes,
        bytes: validated.bytes,
        dimensions,
    }
}

pub fn validate_admission_document(
    original_name: &str,
    bytes: Vec<u8>,
) -> Result<UploadedFile, AppError> {
    let validated = validate_upload(
        original_name,
        bytes,
        UploadPolicy {
            max_bytes: MAX_UPLOAD_BYTES,
            allow_documents: true,
        },
    )?;
    let valid_kind = match validated.mime_type {
        "image/jpeg" | "application/pdf" => true,
        "image/png" => validated.bytes.starts_with(&PNG_SIGNATURE),
        _ => false,
    };
    if !valid_kind {
        return Err(AppError::bad_request_code(
            "INVALID_FILE_TYPE",
            "Berkas harus JPG, PNG, atau PDF",
        ));
    }
    Ok(into_uploaded_file(validated, None))
}

pub fn validate_pdf_upload(original_name: &str, bytes: Vec<u8>) -> Result<UploadedFile, AppError> {
    let validated = validate_upload(
        original_name,
        bytes,
        UploadPolicy {
            max_bytes: MAX_UPLOAD_BYTES,
            allow_documents: true,
        },
    )?;
    if validated.mime_type != "application/pdf" {
        return Err(AppError::bad_request_code(
            "INVALID_FILE_TYPE",
            "Berkas harus PDF dan maksimal 5 MB",
        ));
    }
    Ok(into_uploaded_file(validated, None))
}

pub fn validate_landing_image(
    original_name: &str,
    bytes: Vec<u8>,
) -> Result<UploadedFile, AppError> {
    let validated = validate_upload(
        original_name,
        bytes,
        UploadPolicy {
            max_bytes: MAX_UPLOAD_BYTES,
            allow_documents: false,
        },
    )?;
    let dimensions = parse_image_dimensions(&validated.bytes)?;
    Ok(into_uploaded_file(validated, Some(dimensions)))
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn valid_png() -> Vec<u8> {
        let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        out.extend_from_slice(&13u32.to_be_bytes());
        out.extend_from_slice(b"IHDR");
        out.extend_from_slice(&100u32.to_be_bytes());
        out.extend_from_slice(&200u32.to_be_bytes());
        out.extend_from_slice(&[8, 6, 0, 0, 0]);
        out
    }

    fn valid_jpeg() -> Vec<u8> {
        vec![
            0xFF, 0xD8, 0xFF, 0xC0, 0x00, 0x0B, 8, 0x00, 0x64, 0x00, 0xC8, 3, 1, 0x11, 0, 0xFF,
            0xD9,
        ]
    }

    fn valid_webp() -> Vec<u8> {
        let mut out = b"RIFF\x15\x00\x00\x00WEBPVP8L".to_vec();
        out.extend_from_slice(&5u32.to_le_bytes());
        out.push(0x2F);
        let packed: u32 = 0x63 | (0xC7 << 14);
        out.extend_from_slice(&packed.to_le_bytes());
        out
    }

    #[test]
    fn admission_document_accepts_jpg_png_pdf_and_sanitizes_paths() -> TestResult {
        let jpg = validate_admission_document("../../etc/kk.jpg", valid_jpeg())?;
        assert_eq!(jpg.mime_type, "image/jpeg");
        assert_eq!(jpg.original_name, "kk.jpg");

        let png = validate_admission_document("C:\\fakepath\\..\\foto.png", valid_png())?;
        assert_eq!(png.mime_type, "image/png");
        assert_eq!(png.original_name, "foto.png");

        let pdf = validate_admission_document("ijazah.pdf", b"%PDF-1.7\n1 0 obj".to_vec())?;
        assert_eq!(pdf.mime_type, "application/pdf");
        assert_eq!(pdf.extension, "pdf");
        Ok(())
    }

    #[test]
    fn rejects_polyglot_spoofed_empty_oversized_and_disallowed_types() {
        assert!(
            validate_admission_document(
                "evil.jpg",
                b"<html><script>alert(1)</script></html>".to_vec()
            )
            .is_err()
        );
        assert!(
            validate_admission_document("polyglot.png", b"\x89PNGfake-not-png".to_vec()).is_err()
        );
        assert!(validate_admission_document("banner.webp", valid_webp()).is_err());
        assert!(validate_admission_document("empty.pdf", Vec::new()).is_err());

        let mut oversized = b"%PDF-1.7\n".to_vec();
        oversized.resize(MAX_UPLOAD_BYTES + 1, 0);
        assert!(validate_admission_document("big.pdf", oversized.clone()).is_err());

        assert!(validate_pdf_upload("brosur.pdf", b"%PDF-1.7\nbody".to_vec()).is_ok());
        assert!(validate_pdf_upload("img.jpg", valid_jpeg()).is_err());
        assert!(validate_pdf_upload("big.pdf", oversized).is_err());
    }

    #[test]
    fn landing_image_validates_dimensions_and_rejects_pdf_or_truncated() -> TestResult {
        let webp = validate_landing_image("hero.webp", valid_webp())?;
        assert_eq!(webp.mime_type, "image/webp");
        assert_eq!(
            webp.dimensions,
            Some(ImageDimensions {
                width: 100,
                height: 200
            })
        );
        assert!(validate_landing_image("doc.pdf", b"%PDF-1.7\n".to_vec()).is_err());
        assert!(validate_landing_image("trunc.jpg", vec![0xFF, 0xD8, 0xFF, 0xE0]).is_err());
        Ok(())
    }
}
