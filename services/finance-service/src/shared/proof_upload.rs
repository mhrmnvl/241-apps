use platform_core::error::AppError;
use platform_core::multipart::MultipartFailure;
use platform_core::storage::upload_guard::{file_too_large, invalid_file_type};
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

pub fn validate_proof_upload(
    original_name: &str,
    bytes: Vec<u8>,
) -> Result<ValidatedProof, AppError> {
    if bytes.is_empty() {
        return Err(AppError::bad_request("EMPTY_FILE"));
    }
    if bytes.len() > MAX_PROOF_BYTES {
        return Err(file_too_large(MAX_PROOF_BYTES));
    }
    let (mime_type, extension) =
        detect_proof_magic(&bytes).ok_or_else(|| invalid_file_type(&["PDF", "JPG", "PNG"]))?;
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

pub(crate) fn upload_error(failure: impl Into<MultipartFailure>) -> AppError {
    failure.into().into_error(MAX_PROOF_BYTES)
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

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

    #[test]
    fn rejects_webp_docx_html_empty_and_oversized_files() -> TestResult {
        let mut oversized = b"%PDF-1.7\n".to_vec();
        oversized.resize(MAX_PROOF_BYTES + 1, 0);
        let cases: Vec<(&str, Vec<u8>, StatusCode, &str)> = vec![
            (
                "img.webp",
                b"RIFF\x24\x00\x00\x00WEBPVP8 ".to_vec(),
                StatusCode::BAD_REQUEST,
                "INVALID_FILE_TYPE",
            ),
            (
                "doc.docx",
                b"PK\x03\x04[Content_Types].xmlword/document.xmlPK\x05\x06".to_vec(),
                StatusCode::BAD_REQUEST,
                "INVALID_FILE_TYPE",
            ),
            (
                "xss.html",
                b"<html><script>alert(1)</script></html>".to_vec(),
                StatusCode::BAD_REQUEST,
                "INVALID_FILE_TYPE",
            ),
            (
                "empty.pdf",
                Vec::new(),
                StatusCode::BAD_REQUEST,
                "EMPTY_FILE",
            ),
            (
                "huge.pdf",
                oversized,
                StatusCode::PAYLOAD_TOO_LARGE,
                "FILE_TOO_LARGE",
            ),
        ];
        for (name, bytes, status, code) in cases {
            let err = validate_proof_upload(name, bytes)
                .err()
                .ok_or("expected rejection")?;
            assert_eq!(err.status_code(), status, "{name}");
            assert_eq!(err.into_refusal().code, code, "{name}");
        }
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
