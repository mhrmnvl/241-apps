use axum::extract::Multipart;
use platform_core::error::AppError;
use platform_core::storage::{UploadPolicy, ValidatedUpload, validate_upload};
use sha2::{Digest, Sha256};

pub const MAX_AVATAR_BYTES: usize = 5 * 1024 * 1024;
const MAX_FILENAME_LEN: usize = 128;

pub async fn extract_single_file(mut multipart: Multipart) -> Result<(String, Vec<u8>), AppError> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| AppError::bad_request("Gagal membaca file multipart"))?
    {
        if field.file_name().is_none() && field.name() != Some("file") {
            continue;
        }
        let name = field.file_name().unwrap_or("avatar.bin").to_owned();
        let bytes = field
            .bytes()
            .await
            .map_err(|_| AppError::bad_request("Gagal membaca isi file upload"))?;
        return Ok((name, bytes.to_vec()));
    }
    Err(AppError::bad_request_code(
        "EMPTY_FILE",
        "File upload tidak ditemukan",
    ))
}

pub fn validate_avatar_upload(name: &str, bytes: Vec<u8>) -> Result<ValidatedUpload, AppError> {
    if bytes.is_empty() {
        return Err(AppError::bad_request_code(
            "EMPTY_FILE",
            "File upload tidak boleh kosong",
        ));
    }
    if bytes.len() > MAX_AVATAR_BYTES {
        return Err(AppError::bad_request_code(
            "FILE_TOO_LARGE",
            format!("Ukuran file melebihi batas maksimal {MAX_AVATAR_BYTES} byte"),
        ));
    }
    if is_avif_magic(&bytes) {
        let sha256 = format!("{:x}", Sha256::digest(&bytes));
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
