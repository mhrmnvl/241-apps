use sha2::{Digest, Sha256};

use crate::error::AppError;

const DOCX_MIME: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
const XLSX_MIME: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
const MAX_FILENAME_LEN: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UploadPolicy {
    pub max_bytes: usize,
    pub allow_documents: bool,
}

impl UploadPolicy {
    pub fn evidence() -> Self {
        Self {
            max_bytes: 10 * 1024 * 1024,
            allow_documents: true,
        }
    }

    pub fn image_asset() -> Self {
        Self {
            max_bytes: 2 * 1024 * 1024,
            allow_documents: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedUpload {
    pub bytes: Vec<u8>,
    pub mime_type: &'static str,
    pub extension: &'static str,
    pub sha256: String,
    pub original_name: String,
}

pub fn validate_upload(
    original_name: &str,
    bytes: Vec<u8>,
    policy: UploadPolicy,
) -> Result<ValidatedUpload, AppError> {
    if bytes.is_empty() {
        return Err(AppError::bad_request_code(
            "EMPTY_FILE",
            "File upload tidak boleh kosong",
        ));
    }
    if bytes.len() > policy.max_bytes {
        return Err(AppError::bad_request_code(
            "FILE_TOO_LARGE",
            format!(
                "Ukuran file melebihi batas maksimal {} byte",
                policy.max_bytes
            ),
        ));
    }

    let clean_base = extract_clean_basename(original_name);
    let (mime_type, extension) = detect_file_type(&bytes, &clean_base, policy.allow_documents)?;
    let sanitized_name = finalize_filename(&clean_base, extension);
    let sha256 = format!("{:x}", Sha256::digest(&bytes));

    Ok(ValidatedUpload {
        bytes,
        mime_type,
        extension,
        sha256,
        original_name: sanitized_name,
    })
}

fn detect_file_type(
    bytes: &[u8],
    clean_base: &str,
    allow_documents: bool,
) -> Result<(&'static str, &'static str), AppError> {
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Ok(("image/jpeg", "jpg"));
    }
    if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47]) {
        return Ok(("image/png", "png"));
    }
    if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Ok(("image/webp", "webp"));
    }
    if allow_documents {
        return detect_document_type(bytes, clean_base);
    }
    Err(invalid_file_type())
}

fn detect_document_type(
    bytes: &[u8],
    clean_base: &str,
) -> Result<(&'static str, &'static str), AppError> {
    if bytes.starts_with(b"%PDF-") {
        return Ok(("application/pdf", "pdf"));
    }
    if bytes.starts_with(&[0x50, 0x4B, 0x03, 0x04])
        && contains_bytes(bytes, b"[Content_Types].xml")
        && contains_bytes(bytes, &[0x50, 0x4B, 0x05, 0x06])
    {
        let ext = std::path::Path::new(clean_base).extension();
        if ext.is_some_and(|e| e.eq_ignore_ascii_case("docx")) && contains_bytes(bytes, b"word/") {
            return Ok((DOCX_MIME, "docx"));
        }
        if ext.is_some_and(|e| e.eq_ignore_ascii_case("xlsx")) && contains_bytes(bytes, b"xl/") {
            return Ok((XLSX_MIME, "xlsx"));
        }
    }
    Err(invalid_file_type())
}

fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty()
        && haystack
            .windows(needle.len())
            .any(|window| window == needle)
}

fn invalid_file_type() -> AppError {
    AppError::bad_request_code(
        "INVALID_FILE_TYPE",
        "Tipe file tidak diizinkan atau tidak valid",
    )
}

fn extract_clean_basename(original_name: &str) -> String {
    let raw_leaf = original_name
        .split(['/', '\\'])
        .next_back()
        .unwrap_or("")
        .trim();
    let mut cleaned: String = raw_leaf
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_') {
                ch
            } else {
                '_'
            }
        })
        .collect();
    while cleaned.contains("..") {
        cleaned = cleaned.replace("..", ".");
    }
    cleaned.trim_start_matches('.').to_owned()
}

fn finalize_filename(clean_base: &str, extension: &str) -> String {
    let trimmed = clean_base.trim_matches(['.', '_', '-']);
    if trimmed.is_empty() {
        return format!("upload.{extension}");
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
    let clean_stem = cut.trim_end_matches(['.', '_', '-']);
    if clean_stem.is_empty() {
        return format!("upload{suffix}");
    }
    format!("{clean_stem}{suffix}")
}

#[cfg(test)]
mod tests {
    use axum::body::to_bytes;
    use axum::http::StatusCode;
    use axum::response::IntoResponse;
    use serde_json::Value;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn error_json(err: AppError) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
        let resp = err.into_response();
        let status = resp.status();
        let raw = to_bytes(resp.into_body(), usize::MAX).await?;
        let json: Value = serde_json::from_slice(&raw)?;
        Ok((status, json))
    }

    #[test]
    fn validates_jpeg_png_and_webp_with_sha256() -> TestResult {
        let jpeg = validate_upload(
            "photo.jpg",
            vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10],
            UploadPolicy::image_asset(),
        )?;
        assert_eq!(jpeg.mime_type, "image/jpeg");
        assert_eq!(jpeg.extension, "jpg");
        assert_eq!(
            jpeg.sha256,
            "fc16d7dcee9cae83ef3923222a81ccd8fe96c9d25fdb7f504d66f1011e0cd870"
        );

        let png = validate_upload(
            "avatar.png",
            vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00],
            UploadPolicy::image_asset(),
        )?;
        assert_eq!(png.mime_type, "image/png");
        assert_eq!(png.extension, "png");

        let webp = validate_upload(
            "banner.webp",
            b"RIFF\x24\x00\x00\x00WEBPVP8 ".to_vec(),
            UploadPolicy::image_asset(),
        )?;
        assert_eq!(webp.mime_type, "image/webp");
        assert_eq!(webp.extension, "webp");
        Ok(())
    }

    #[test]
    fn validates_documents_when_allowed_by_policy() -> TestResult {
        let pdf = validate_upload(
            "report.pdf",
            b"%PDF-1.7\n1 0 obj".to_vec(),
            UploadPolicy::evidence(),
        )?;
        assert_eq!(pdf.mime_type, "application/pdf");
        assert_eq!(pdf.extension, "pdf");

        let mut docx_bytes = b"PK\x03\x04[Content_Types].xmlword/document.xml".to_vec();
        docx_bytes.extend_from_slice(&[0x50, 0x4B, 0x05, 0x06, 0x00, 0x00]);
        let docx = validate_upload("surat.docx", docx_bytes, UploadPolicy::evidence())?;
        assert_eq!(docx.mime_type, DOCX_MIME);
        assert_eq!(docx.extension, "docx");

        let mut xlsx_bytes = b"PK\x03\x04[Content_Types].xmlxl/workbook.xml".to_vec();
        xlsx_bytes.extend_from_slice(&[0x50, 0x4B, 0x05, 0x06, 0x00, 0x00]);
        let xlsx = validate_upload("Rekap.XLSX", xlsx_bytes, UploadPolicy::evidence())?;
        assert_eq!(xlsx.mime_type, XLSX_MIME);
        assert_eq!(xlsx.extension, "xlsx");
        Ok(())
    }

    #[tokio::test]
    async fn rejects_spoofed_html_empty_oversized_zip_and_disallowed_pdf() -> TestResult {
        let html_err = validate_upload(
            "photo.jpg",
            b"<html><script>alert(1)</script></html>".to_vec(),
            UploadPolicy::evidence(),
        )
        .err()
        .ok_or("expected html spoof error")?;
        let (status, body) = error_json(html_err).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["code"], "INVALID_FILE_TYPE");

        let empty_err = validate_upload("photo.jpg", Vec::new(), UploadPolicy::evidence())
            .err()
            .ok_or("expected empty file error")?;
        assert_eq!(empty_err.status_code(), StatusCode::BAD_REQUEST);

        let tiny_policy = UploadPolicy {
            max_bytes: 3,
            allow_documents: true,
        };
        let large_err = validate_upload("photo.jpg", vec![0xFF, 0xD8, 0xFF, 0xE0], tiny_policy)
            .err()
            .ok_or("expected oversized error")?;
        assert_eq!(large_err.status_code(), StatusCode::BAD_REQUEST);

        let pdf_err = validate_upload(
            "doc.pdf",
            b"%PDF-1.7\n".to_vec(),
            UploadPolicy::image_asset(),
        )
        .err()
        .ok_or("expected policy rejection")?;
        let (pdf_status, pdf_body) = error_json(pdf_err).await?;
        assert_eq!(pdf_status, StatusCode::BAD_REQUEST);
        assert_eq!(pdf_body["code"], "INVALID_FILE_TYPE");

        let zip_err = validate_upload(
            "archive.zip",
            vec![0x50, 0x4B, 0x03, 0x04, 0x14, 0x00],
            UploadPolicy::evidence(),
        )
        .err()
        .ok_or("expected plain zip rejection")?;
        let (zip_status, zip_body) = error_json(zip_err).await?;
        assert_eq!(zip_status, StatusCode::BAD_REQUEST);
        assert_eq!(zip_body["code"], "INVALID_FILE_TYPE");
        Ok(())
    }

    #[test]
    fn sanitizes_path_traversal_characters_in_original_name() -> TestResult {
        let jpeg = vec![0xFF, 0xD8, 0xFF, 0xE0];

        let unix = validate_upload(
            "../../etc/passwd.jpg",
            jpeg.clone(),
            UploadPolicy::image_asset(),
        )?;
        assert!(!unix.original_name.contains(".."));
        assert!(!unix.original_name.contains('/'));
        assert_eq!(unix.original_name, "passwd.jpg");

        let win = validate_upload(
            "C:\\fakepath\\..\\..\\secret.jpg",
            jpeg.clone(),
            UploadPolicy::image_asset(),
        )?;
        assert!(!win.original_name.contains(".."));
        assert!(!win.original_name.contains('\\'));
        assert_eq!(win.original_name, "secret.jpg");

        let dots_only = validate_upload("../..", jpeg, UploadPolicy::image_asset())?;
        assert_eq!(dots_only.original_name, "upload.jpg");
        assert!(!dots_only.original_name.contains(".."));
        assert!(!dots_only.original_name.contains('/'));
        Ok(())
    }

    #[test]
    fn policy_presets_enforce_size_limits_and_document_allowance() {
        let mut two_mib = vec![0xFF, 0xD8, 0xFF];
        two_mib.resize(2 * 1024 * 1024, 0);
        assert!(validate_upload("ok.jpg", two_mib.clone(), UploadPolicy::image_asset()).is_ok());

        two_mib.push(0);
        assert!(validate_upload("too_big.jpg", two_mib, UploadPolicy::image_asset()).is_err());

        let mut ten_mib = b"%PDF-1.7\n".to_vec();
        ten_mib.resize(10 * 1024 * 1024, 0);
        assert!(validate_upload("ok.pdf", ten_mib.clone(), UploadPolicy::evidence()).is_ok());

        ten_mib.push(0);
        assert!(validate_upload("too_big.pdf", ten_mib, UploadPolicy::evidence()).is_err());
    }

    #[tokio::test]
    async fn rejects_non_office_or_truncated_zip_disguised_as_docx_or_xlsx() -> TestResult {
        let mut plain_zip_as_docx = b"PK\x03\x04META-INF/MANIFEST.MF".to_vec();
        plain_zip_as_docx.extend_from_slice(&[0x50, 0x4B, 0x05, 0x06]);
        let err_zip = validate_upload(
            "malicious.docx",
            plain_zip_as_docx,
            UploadPolicy::evidence(),
        )
        .err()
        .ok_or("expected non-office zip disguised as docx to fail")?;
        let (status, body) = error_json(err_zip).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["code"], "INVALID_FILE_TYPE");

        let truncated = vec![0x50, 0x4B, 0x03, 0x04];
        let err_trunc = validate_upload("truncated.docx", truncated, UploadPolicy::evidence())
            .err()
            .ok_or("expected truncated zip disguised as docx to fail")?;
        assert_eq!(err_trunc.status_code(), StatusCode::BAD_REQUEST);

        let mut xlsx_as_docx = b"PK\x03\x04[Content_Types].xmlxl/workbook.xml".to_vec();
        xlsx_as_docx.extend_from_slice(&[0x50, 0x4B, 0x05, 0x06]);
        let err_mismatch = validate_upload("mismatch.docx", xlsx_as_docx, UploadPolicy::evidence())
            .err()
            .ok_or("expected xl archive named docx to fail")?;
        assert_eq!(err_mismatch.status_code(), StatusCode::BAD_REQUEST);
        Ok(())
    }

    #[test]
    fn preserves_extension_when_filename_exceeds_max_length() -> TestResult {
        let pdf_bytes = b"%PDF-1.7\nbody".to_vec();
        let long_pdf_name = format!("{}-_.pdf", "a".repeat(123));
        let pdf = validate_upload(&long_pdf_name, pdf_bytes, UploadPolicy::evidence())?;
        assert!(pdf.original_name.len() <= MAX_FILENAME_LEN);
        assert_eq!(pdf.original_name, format!("{}.pdf", "a".repeat(123)));

        let jpeg_bytes = vec![0xFF, 0xD8, 0xFF, 0xE0];
        let long_jpg_name = format!("{}.jpg", "b".repeat(135));
        let jpg = validate_upload(
            &long_jpg_name,
            jpeg_bytes.clone(),
            UploadPolicy::image_asset(),
        )?;
        assert_eq!(jpg.original_name.len(), MAX_FILENAME_LEN);
        assert_eq!(jpg.original_name, format!("{}.jpg", "b".repeat(124)));

        let no_ext_long = "c".repeat(140);
        let no_ext = validate_upload(&no_ext_long, jpeg_bytes, UploadPolicy::image_asset())?;
        assert_eq!(no_ext.original_name, format!("{}.jpg", "c".repeat(124)));
        Ok(())
    }
}
