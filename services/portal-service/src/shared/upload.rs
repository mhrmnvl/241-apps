use axum::body::Body;
use axum::extract::Multipart;
use axum::http::header::{CACHE_CONTROL, CONTENT_LENGTH, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use platform_core::error::AppError;
use platform_core::multipart::{MultipartFailure, read_single_file};
use platform_core::storage::{UploadPolicy, ValidatedUpload, validate_upload};

use super::visibility::AppKey;
use platform_core::storage::sigv4::sha256_hex;

pub const MAX_UPLOAD_BYTES: usize = 5 * 1024 * 1024;
pub const MAX_UPLOAD_BODY_BYTES: usize = 6 * 1024 * 1024;
const MAX_FILENAME_LEN: usize = 128;

pub type ValidatedPortalUpload = ValidatedUpload;

fn upload_error(failure: impl Into<MultipartFailure>) -> AppError {
    match failure.into() {
        MultipartFailure::TooLarge => {
            AppError::bad_request_code("FILE_TOO_LARGE", "Ukuran file melebihi batas maksimal 5 MB")
        }
        MultipartFailure::Invalid(err) => AppError::bad_request_code(
            "INVALID_MULTIPART",
            format!("Gagal membaca data multipart: {err}"),
        ),
        MultipartFailure::Missing => {
            AppError::bad_request_code("EMPTY_FILE", "File upload wajib diisi")
        }
        MultipartFailure::Duplicate => AppError::bad_request_code(
            "INVALID_MULTIPART",
            "Hanya satu file yang diizinkan per unggahan",
        ),
    }
}

pub async fn extract_single_file(multipart: Multipart) -> Result<(String, Vec<u8>), AppError> {
    let file = read_single_file(multipart, "file", "upload")
        .await
        .map_err(upload_error)?;
    Ok((file.name, file.bytes))
}

pub fn validate_portal_upload(
    name: &str,
    bytes: Vec<u8>,
    allow_pdf: bool,
) -> Result<ValidatedPortalUpload, AppError> {
    if bytes.len() <= MAX_UPLOAD_BYTES
        && (bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a"))
    {
        let sha256 = sha256_hex(&bytes);
        return Ok(ValidatedPortalUpload {
            bytes,
            mime_type: "image/gif",
            extension: "gif",
            sha256,
            original_name: sanitize_gif_filename(name),
        });
    }
    let validated = validate_upload(
        name,
        bytes,
        UploadPolicy {
            max_bytes: MAX_UPLOAD_BYTES,
            allow_documents: allow_pdf,
        },
    )?;
    if matches!(
        validated.mime_type,
        "image/jpeg" | "image/png" | "image/webp" | "application/pdf"
    ) {
        Ok(validated)
    } else {
        Err(AppError::bad_request_code(
            "INVALID_FILE_TYPE",
            "Tipe file harus JPG, PNG, WebP, GIF, atau PDF",
        ))
    }
}

fn clean_ascii(raw: &str, allow_dot: bool) -> String {
    raw.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_') || (allow_dot && c == '.') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn sanitize_gif_filename(original: &str) -> String {
    let leaf = original.split(['/', '\\']).next_back().unwrap_or("").trim();
    let mut cleaned = clean_ascii(leaf, true);
    while cleaned.contains("..") {
        cleaned = cleaned.replace("..", ".");
    }
    let trimmed = cleaned.trim_matches(['.', '_', '-']);
    if trimmed.is_empty() {
        return "upload.gif".to_owned();
    }
    if trimmed.len() <= MAX_FILENAME_LEN {
        return trimmed.to_owned();
    }
    let stem = trimmed
        .rsplit_once('.')
        .filter(|(_, ext)| ext.eq_ignore_ascii_case("gif"))
        .map_or(trimmed, |(head, _)| head);
    let cut = stem
        .get(..MAX_FILENAME_LEN - 4)
        .unwrap_or(stem)
        .trim_end_matches(['.', '_', '-']);
    if cut.is_empty() {
        "upload.gif".to_owned()
    } else {
        format!("{cut}.gif")
    }
}

fn sanitize_segment(raw: &str, fallback: &str) -> String {
    let mut cleaned = clean_ascii(raw.trim(), false);
    while cleaned.contains("__") {
        cleaned = cleaned.replace("__", "_");
    }
    let trimmed = cleaned.trim_matches(['_', '-']);
    if trimmed.is_empty() {
        fallback.to_owned()
    } else {
        trimmed.get(..64).unwrap_or(trimmed).to_owned()
    }
}

pub fn build_storage_key(app_key: AppKey, category_name: Option<&str>, filename: &str) -> String {
    let folder =
        category_name.map_or_else(|| "Umum".to_owned(), |name| sanitize_segment(name, "Umum"));
    let leaf = filename
        .split(['/', '\\'])
        .next_back()
        .unwrap_or("")
        .replace("..", ".");
    let safe_file = leaf.trim_start_matches('.');
    let final_file = if safe_file.is_empty() {
        "upload"
    } else {
        safe_file
    };
    format!("{}/files/{folder}/{final_file}", app_key.as_lower())
}

pub fn sanitize_image_mime(mime: &str) -> &'static str {
    let base = mime
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    match base.as_str() {
        "image/jpeg" | "image/jpg" => "image/jpeg",
        "image/png" => "image/png",
        "image/webp" => "image/webp",
        "image/gif" => "image/gif",
        _ => "application/octet-stream",
    }
}

pub fn inline_image_response(bytes: Vec<u8>, mime: &str) -> Response {
    let safe_mime = sanitize_image_mime(mime);
    let content_length = HeaderValue::from_str(&bytes.len().to_string())
        .unwrap_or_else(|_| HeaderValue::from_static("0"));
    (
        StatusCode::OK,
        [
            (CONTENT_TYPE, HeaderValue::from_static(safe_mime)),
            (CONTENT_LENGTH, content_length),
            (X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
            (CACHE_CONTROL, HeaderValue::from_static("private, no-store")),
        ],
        Body::from(bytes),
    )
        .into_response()
}
