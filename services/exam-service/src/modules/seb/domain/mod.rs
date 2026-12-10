pub(super) mod builder;
pub(super) mod verifier;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::ExamError;
use crate::shared::upload_magic::SEB_CONFIG_MAX_BYTES;

pub use verifier::{SebProof, SebVerification};

pub(super) const MAX_SEB_NAME_LEN: usize = 100;
pub(super) const MIN_QUIT_PASSWORD_LEN: usize = 6;
pub(super) const MAX_QUIT_PASSWORD_LEN: usize = 100;
pub(super) const MAX_PAGE_URL_LEN: usize = 2048;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SebConfigRecord {
    pub id: Uuid,
    pub name: String,
    pub config_key: String,
    pub storage_key: String,
    pub active: bool,
    pub created_by_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SebConfigDto {
    pub id: Uuid,
    pub name: String,
    pub config_key: String,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<SebConfigRecord> for SebConfigDto {
    fn from(value: SebConfigRecord) -> Self {
        Self {
            id: value.id,
            name: value.name,
            config_key: value.config_key,
            active: value.active,
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ActiveSebConfigDto {
    pub id: Uuid,
    pub name: String,
}

impl From<SebConfigRecord> for ActiveSebConfigDto {
    fn from(value: SebConfigRecord) -> Self {
        Self {
            id: value.id,
            name: value.name,
        }
    }
}

#[derive(Debug, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateSebConfigForm {
    pub name: String,
    pub config_key: String,
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GenerateSebConfigRequest {
    pub name: String,
    #[serde(default)]
    pub quit_password: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSebConfigRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub active: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CheckSebRequest {
    #[serde(default)]
    pub seb: Option<SebProof>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CheckSebResponseDto {
    pub matched: bool,
    pub config_name: Option<String>,
}

impl From<SebVerification> for CheckSebResponseDto {
    fn from(value: SebVerification) -> Self {
        Self {
            matched: value.verified,
            config_name: value.config_name,
        }
    }
}

pub(super) fn build_seb_storage_key(id: Uuid) -> String {
    format!("seb-configs/{id}.seb")
}

pub(super) fn validate_seb_name(name: &str) -> Result<String, ExamError> {
    if name.trim().is_empty() {
        return Err(ExamError::bad_request("Nama konfigurasi wajib diisi"));
    }
    if name.chars().count() > MAX_SEB_NAME_LEN {
        return Err(ExamError::bad_request(
            "Nama konfigurasi maksimal 100 karakter",
        ));
    }
    Ok(name.to_owned())
}

pub(super) fn validate_config_key(raw: &str) -> Result<String, ExamError> {
    let key = raw.to_ascii_lowercase();
    let valid = key.len() == 64 && key.bytes().all(|b| b.is_ascii_hexdigit());
    if !valid {
        return Err(ExamError::bad_request(
            "Config Key harus 64 karakter heksadesimal",
        ));
    }
    Ok(key)
}

pub(super) fn validate_seb_filename(name: &str) -> Result<(), ExamError> {
    if !name.to_ascii_lowercase().ends_with(".seb") {
        return Err(ExamError::bad_request(
            "Berkas konfigurasi harus berakhiran .seb",
        ));
    }
    Ok(())
}

pub(super) fn validate_seb_file_bytes(bytes: &[u8]) -> Result<(), ExamError> {
    if bytes.is_empty() {
        return Err(ExamError::bad_request(
            "Berkas konfigurasi tidak boleh kosong",
        ));
    }
    if bytes.len() > SEB_CONFIG_MAX_BYTES {
        return Err(ExamError::payload_too_large("Ukuran berkas maksimal 1 MB"));
    }
    Ok(())
}

pub(super) fn validate_quit_password(password: Option<&str>) -> Result<Option<String>, ExamError> {
    let Some(pw) = password else {
        return Ok(None);
    };
    let len = pw.chars().count();
    if !(MIN_QUIT_PASSWORD_LEN..=MAX_QUIT_PASSWORD_LEN).contains(&len) {
        return Err(ExamError::bad_request(
            "Kata sandi keluar harus antara 6 hingga 100 karakter",
        ));
    }
    Ok(Some(pw.to_owned()))
}

pub(super) fn validate_seb_proof(proof: &SebProof) -> Result<(), ExamError> {
    let key_valid = proof.config_key_hash.len() == 64
        && proof.config_key_hash.bytes().all(|b| b.is_ascii_hexdigit());
    if !key_valid {
        return Err(ExamError::bad_request(
            "Config Key Hash harus 64 karakter heksadesimal",
        ));
    }
    if proof.page_url.is_empty() || proof.page_url.chars().count() > MAX_PAGE_URL_LEN {
        return Err(ExamError::bad_request("URL halaman tidak valid"));
    }
    Ok(())
}

pub(super) fn validate_origin<'a>(
    origin: Option<&'a str>,
    allowed_origins: &[String],
) -> Result<&'a str, ExamError> {
    match origin {
        Some(value) if allowed_origins.iter().any(|allowed| allowed == value) => Ok(value),
        _ => Err(ExamError::bad_request(
            "Buat konfigurasi dari aplikasi ujian",
        )),
    }
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use uuid::Uuid;

    use super::*;

    #[test]
    fn validates_config_key_hex64_and_lowercases() -> Result<(), ExamError> {
        let upper = "A".repeat(64);
        assert_eq!(validate_config_key(&upper)?, "a".repeat(64));

        for bad in ["xyz", &"a".repeat(63), &"a".repeat(65), &"g".repeat(64)] {
            let err = validate_config_key(bad)
                .err()
                .map(|e| (e.status_code(), e.to_string()));
            assert_eq!(
                err,
                Some((
                    StatusCode::BAD_REQUEST,
                    "Config Key harus 64 karakter heksadesimal".to_owned()
                ))
            );
        }
        Ok(())
    }

    #[test]
    fn validates_filename_size_and_name() -> Result<(), ExamError> {
        validate_seb_filename("lab.seb")?;
        validate_seb_filename("LAB.SEB")?;
        assert_eq!(
            validate_seb_filename("lab.txt")
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        validate_seb_file_bytes(&vec![1u8; SEB_CONFIG_MAX_BYTES])?;
        assert_eq!(
            validate_seb_file_bytes(&vec![1u8; SEB_CONFIG_MAX_BYTES + 1])
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::PAYLOAD_TOO_LARGE)
        );
        assert_eq!(
            validate_seb_file_bytes(&[]).err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        assert_eq!(validate_seb_name("Lab 1")?, "Lab 1");
        assert_eq!(
            validate_seb_name("   ").err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        assert_eq!(
            validate_seb_name(&"a".repeat(101))
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }

    #[test]
    fn validates_quit_password_origin_proof_and_storage_key() -> Result<(), ExamError> {
        assert_eq!(validate_quit_password(None)?, None);
        assert_eq!(
            validate_quit_password(Some("123456"))?,
            Some("123456".to_owned())
        );
        assert_eq!(
            validate_quit_password(Some("12345"))
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let allowed = vec!["https://exam.example".to_owned()];
        assert_eq!(
            validate_origin(Some("https://exam.example"), &allowed)?,
            "https://exam.example"
        );
        assert_eq!(
            validate_origin(Some("https://evil.example"), &allowed)
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        assert_eq!(
            validate_origin(None, &allowed)
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        validate_seb_proof(&SebProof {
            config_key_hash: "a".repeat(64),
            page_url: "https://exam.example/my-exams".to_owned(),
        })?;
        assert_eq!(
            validate_seb_proof(&SebProof {
                config_key_hash: "short".to_owned(),
                page_url: "https://exam.example/my-exams".to_owned(),
            })
            .err()
            .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let id = Uuid::nil();
        assert_eq!(build_seb_storage_key(id), format!("seb-configs/{id}.seb"));
        Ok(())
    }
}
