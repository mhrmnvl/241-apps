use std::collections::HashSet;

use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use uuid::Uuid;

use crate::shared::http_utils::require_trimmed_non_empty;

pub const MAX_TITLE_CHARS: usize = 100;
pub const MAX_DESCRIPTION_CHARS: usize = 255;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadRow {
    pub id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub file_key: String,
    pub file_name: String,
    pub size_bytes: i32,
    pub sort_order: i32,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub(crate) fn download_storage_key(object_id: Uuid) -> String {
    format!("admission-downloads/{object_id}.pdf")
}

pub(crate) fn validate_title(raw: &str) -> Result<String, AppError> {
    require_trimmed_non_empty(
        raw,
        MAX_TITLE_CHARS,
        "Judul berkas wajib diisi",
        "Judul berkas maksimal 100 karakter",
    )
}

pub(crate) fn clean_description(raw: &str) -> Result<Option<String>, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > MAX_DESCRIPTION_CHARS {
        return Err(AppError::bad_request("Deskripsi maksimal 255 karakter"));
    }
    Ok(Some(trimmed.to_owned()))
}

pub(crate) fn parse_is_active(raw: &str) -> Result<Option<bool>, AppError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" => Ok(None),
        "true" | "1" => Ok(Some(true)),
        "false" | "0" => Ok(Some(false)),
        _ => Err(AppError::bad_request("Nilai isActive harus berupa boolean")),
    }
}

pub(crate) fn validate_reorder_ids(existing: &[Uuid], given: &[Uuid]) -> Result<(), AppError> {
    if given.is_empty() {
        return Err(AppError::bad_request("Urutan berkas tidak lengkap"));
    }
    let existing_set: HashSet<Uuid> = existing.iter().copied().collect();
    let given_set: HashSet<Uuid> = given.iter().copied().collect();
    if given_set.len() != given.len()
        || given_set.len() != existing_set.len()
        || given.iter().any(|id| !existing_set.contains(id))
    {
        return Err(AppError::bad_request("Urutan berkas tidak lengkap"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_title_description_and_is_active_fields() -> TestResult {
        assert_eq!(validate_title("  Brosur PPDB  ")?, "Brosur PPDB");
        assert!(validate_title("   ").is_err());
        assert!(validate_title(&"x".repeat(101)).is_err());

        assert_eq!(clean_description("   ")?, None);
        assert_eq!(
            clean_description("  Info biaya  ")?,
            Some("Info biaya".to_owned())
        );
        assert!(clean_description(&"x".repeat(256)).is_err());

        assert_eq!(parse_is_active("true")?, Some(true));
        assert_eq!(parse_is_active("false")?, Some(false));
        assert_eq!(parse_is_active("1")?, Some(true));
        assert_eq!(parse_is_active("0")?, Some(false));
        assert_eq!(parse_is_active(" ")?, None);
        assert!(parse_is_active("maybe").is_err());
        Ok(())
    }

    #[test]
    fn validates_reorder_ids_and_formats_storage_key() {
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let c = Uuid::new_v4();
        assert!(validate_reorder_ids(&[a, b], &[b, a]).is_ok());
        assert!(validate_reorder_ids(&[], &[]).is_err());
        assert!(validate_reorder_ids(&[a, b], &[a]).is_err());
        assert!(validate_reorder_ids(&[a, b], &[a, a]).is_err());
        assert!(validate_reorder_ids(&[a, b], &[a, c]).is_err());

        let key = download_storage_key(a);
        assert_eq!(key, format!("admission-downloads/{a}.pdf"));
    }
}
