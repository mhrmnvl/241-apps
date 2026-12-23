use axum::extract::Multipart;
use axum::extract::multipart::Field;
use platform_core::error::AppError;
use platform_core::multipart::MultipartFailure;
use platform_core::storage::upload_guard::{file_too_large, invalid_file_type};
use uuid::Uuid;

use super::super::domain::{RDM_MAX_UPLOAD_BYTES, RDM_OCTET_STREAM_MIME, RDM_XLSX_MIME};
use super::super::domain_naming::has_xlsx_extension;

pub(super) struct ParsedRdmUpload {
    pub file_name: String,
    pub file_bytes: Vec<u8>,
    pub teaching_assignment_id: Uuid,
    pub item_ids: Option<Vec<Uuid>>,
}

fn upload_error(failure: impl Into<MultipartFailure>) -> AppError {
    failure.into().into_error(RDM_MAX_UPLOAD_BYTES)
}

async fn read_validated_xlsx(mut field: Field<'_>) -> Result<(String, Vec<u8>), AppError> {
    let file_name = field.file_name().unwrap_or_default().to_owned();
    if !has_xlsx_extension(&file_name) {
        return Err(invalid_file_type(&["XLSX"]));
    }
    let mime = field.content_type().unwrap_or(RDM_OCTET_STREAM_MIME);
    if mime != RDM_XLSX_MIME && mime != RDM_OCTET_STREAM_MIME {
        return Err(invalid_file_type(&["XLSX"]));
    }

    let mut bytes = Vec::new();
    while let Some(chunk) = field.chunk().await.map_err(upload_error)? {
        if bytes.len().saturating_add(chunk.len()) > RDM_MAX_UPLOAD_BYTES {
            return Err(file_too_large(RDM_MAX_UPLOAD_BYTES));
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok((file_name, bytes))
}

async fn parse_uuid_field(field: Field<'_>, label: &str) -> Result<Option<Uuid>, AppError> {
    let text = field.text().await.map_err(upload_error)?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    Uuid::parse_str(trimmed)
        .map(Some)
        .map_err(|_| AppError::bad_request("INVALID_REQUEST").with("field", label))
}

fn choose_item_ids(plain: Vec<Uuid>, bracket: Vec<Uuid>) -> Option<Vec<Uuid>> {
    if !plain.is_empty() {
        Some(plain)
    } else if !bracket.is_empty() {
        Some(bracket)
    } else {
        None
    }
}

pub(super) async fn extract_rdm_upload(
    mut multipart: Multipart,
    accept_item_ids: bool,
) -> Result<ParsedRdmUpload, AppError> {
    let mut file: Option<(String, Vec<u8>)> = None;
    let mut ta_id: Option<Uuid> = None;
    let mut plain_ids: Vec<Uuid> = Vec::new();
    let mut bracket_ids: Vec<Uuid> = Vec::new();

    while let Some(field) = multipart.next_field().await.map_err(upload_error)? {
        match field.name() {
            Some("file") => {
                if file.is_some() {
                    return Err(AppError::bad_request("INVALID_MULTIPART"));
                }
                file = Some(read_validated_xlsx(field).await?);
            }
            Some("teachingAssignmentId") => {
                ta_id = parse_uuid_field(field, "teachingAssignmentId").await?;
            }
            Some("itemIds") if accept_item_ids => {
                if let Some(id) = parse_uuid_field(field, "itemIds").await? {
                    plain_ids.push(id);
                }
            }
            Some("itemIds[]") if accept_item_ids => {
                if let Some(id) = parse_uuid_field(field, "itemIds").await? {
                    bracket_ids.push(id);
                }
            }
            _ => {}
        }
    }

    let (file_name, file_bytes) = file.ok_or_else(|| AppError::bad_request("EMPTY_FILE"))?;
    let teaching_assignment_id = ta_id.ok_or_else(|| {
        AppError::bad_request("INVALID_REQUEST").with("field", "teachingAssignmentId")
    })?;
    Ok(ParsedRdmUpload {
        file_name,
        file_bytes,
        teaching_assignment_id,
        item_ids: choose_item_ids(plain_ids, bracket_ids),
    })
}
