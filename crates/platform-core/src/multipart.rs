use std::collections::HashMap;

use axum::extract::Multipart;
use axum::extract::multipart::{Field, MultipartError};
use axum::http::StatusCode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadedFile {
    pub name: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MultipartFailure {
    Missing,
    Duplicate,
    TooLarge,
    Invalid(String),
}

impl From<MultipartError> for MultipartFailure {
    fn from(err: MultipartError) -> Self {
        if err.status() == StatusCode::PAYLOAD_TOO_LARGE || hit_length_limit(&err) {
            Self::TooLarge
        } else {
            Self::Invalid(err.to_string())
        }
    }
}

fn hit_length_limit(err: &dyn std::error::Error) -> bool {
    std::iter::successors(Some(err), |source| source.source()).any(|source| {
        source
            .to_string()
            .to_ascii_lowercase()
            .contains("length limit")
    })
}

pub async fn read_file_field(
    field: Field<'_>,
    fallback_name: &str,
) -> Result<UploadedFile, MultipartFailure> {
    let name = field
        .file_name()
        .filter(|name| !name.trim().is_empty())
        .unwrap_or(fallback_name)
        .to_owned();
    let bytes = field.bytes().await?.to_vec();
    Ok(UploadedFile { name, bytes })
}

pub async fn read_file_and_fields(
    mut multipart: Multipart,
    file_field: &str,
    fallback_name: &str,
    max_file_bytes: usize,
) -> Result<(Option<UploadedFile>, HashMap<String, String>), MultipartFailure> {
    let mut file = None;
    let mut fields = HashMap::new();
    while let Some(field) = multipart.next_field().await? {
        let Some(name) = field.name().map(str::to_owned) else {
            continue;
        };
        if name != file_field {
            fields.insert(name, field.text().await?);
        } else if file.is_some() {
            return Err(MultipartFailure::Duplicate);
        } else {
            let upload = read_file_field(field, fallback_name).await?;
            if upload.bytes.len() > max_file_bytes {
                return Err(MultipartFailure::TooLarge);
            }
            file = Some(upload);
        }
    }
    Ok((file, fields))
}

pub async fn read_single_file(
    mut multipart: Multipart,
    file_field: &str,
    fallback_name: &str,
) -> Result<UploadedFile, MultipartFailure> {
    let mut file = None;
    while let Some(field) = multipart.next_field().await? {
        if field.name() != Some(file_field) {
            continue;
        }
        if file.is_some() {
            return Err(MultipartFailure::Duplicate);
        }
        file = Some(read_file_field(field, fallback_name).await?);
    }
    file.ok_or(MultipartFailure::Missing)
}
