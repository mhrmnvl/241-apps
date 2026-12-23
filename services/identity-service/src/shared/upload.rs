use platform_core::error::AppError;
use platform_core::storage::upload_guard::file_too_large;
use platform_core::storage::{UploadPolicy, ValidatedUpload, validate_upload};

use super::sha256_bytes_hex;

pub const MAX_AVATAR_BYTES: usize = 5 * 1024 * 1024;
const MAX_FILENAME_LEN: usize = 128;

pub fn validate_avatar_upload(name: &str, bytes: Vec<u8>) -> Result<ValidatedUpload, AppError> {
    if bytes.is_empty() {
        return Err(AppError::bad_request("EMPTY_FILE"));
    }
    if bytes.len() > MAX_AVATAR_BYTES {
        return Err(file_too_large(MAX_AVATAR_BYTES).with("max", MAX_AVATAR_BYTES));
    }
    if is_avif_magic(&bytes) {
        let sha256 = sha256_bytes_hex(&bytes);
        return Ok(ValidatedUpload {
            bytes,
            mime_type: "image/avif",
            extension: "avif",
            sha256,
            original_name: sanitize_avif_name(name),
        });
    }
    validate_upload(
        name,
        bytes,
        UploadPolicy {
            max_bytes: MAX_AVATAR_BYTES,
            allow_documents: false,
        },
    )
}

fn is_avif_magic(bytes: &[u8]) -> bool {
    if bytes.len() < 12 || &bytes[4..8] != b"ftyp" {
        return false;
    }
    let major = &bytes[8..12];
    if major == b"avif" || major == b"avis" {
        return true;
    }
    let scan_end = bytes.len().min(64);
    bytes
        .get(12..scan_end)
        .is_some_and(|rest| rest.windows(4).any(|w| w == b"avif" || w == b"avis"))
}

fn sanitize_avif_name(original: &str) -> String {
    let leaf = original.split(['/', '\\']).next_back().unwrap_or("").trim();
    let cleaned: String = leaf
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches(['.', '_', '-']);
    if trimmed.is_empty() {
        return "upload.avif".to_owned();
    }
    if trimmed.len() <= MAX_FILENAME_LEN {
        return trimmed.to_owned();
    }
    let cut = trimmed.get(..MAX_FILENAME_LEN - 5).unwrap_or(trimmed);
    format!("{}.avif", cut.trim_end_matches(['.', '_', '-']))
}
