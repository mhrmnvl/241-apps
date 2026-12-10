use axum::extract::Multipart;
use axum::extract::multipart::{Field, MultipartError};
use axum::http::StatusCode;
use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::{RDM_MAX_UPLOAD_BYTES, RDM_OCTET_STREAM_MIME, RDM_XLSX_MIME};

pub(super) struct ParsedRdmUpload {
    pub file_name: String,
    pub file_bytes: Vec<u8>,
    pub teaching_assignment_id: Uuid,
    pub item_ids: Option<Vec<Uuid>>,
}

fn map_multipart_err(err: &MultipartError) -> AppError {
    if err.status() == StatusCode::PAYLOAD_TOO_LARGE {
        return AppError::bad_request("Ukuran file maksimal 2 MB");
    }
    AppError::bad_request(format!("Gagal membaca data multipart: {err}"))
}

async fn read_validated_xlsx(mut field: Field<'_>) -> Result<(String, Vec<u8>), AppError> {
    let file_name = field.file_name().unwrap_or_default().to_owned();
    let has_xlsx_ext =
        file_name.len() >= 5 && file_name[file_name.len() - 5..].eq_ignore_ascii_case(".xlsx");
    if !has_xlsx_ext {
        return Err(AppError::bad_request("File harus berformat .xlsx"));
    }
    let mime = field.content_type().unwrap_or(RDM_OCTET_STREAM_MIME);
    if mime != RDM_XLSX_MIME && mime != RDM_OCTET_STREAM_MIME {
        return Err(AppError::bad_request("File harus berformat .xlsx"));
    }

    let mut bytes = Vec::new();
    while let Some(chunk) = field.chunk().await.map_err(|err| map_multipart_err(&err))? {
        if bytes.len().saturating_add(chunk.len()) > RDM_MAX_UPLOAD_BYTES {
            return Err(AppError::bad_request("Ukuran file maksimal 2 MB"));
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok((file_name, bytes))
}

async fn parse_uuid_field(field: Field<'_>, label: &str) -> Result<Option<Uuid>, AppError> {
    let text = field.text().await.map_err(|err| map_multipart_err(&err))?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    Uuid::parse_str(trimmed)
        .map(Some)
        .map_err(|_| AppError::bad_request(format!("{label} harus berupa UUID yang valid")))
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

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|err| map_multipart_err(&err))?
    {
        match field.name() {
            Some("file") => {
                if file.is_some() {
                    return Err(AppError::bad_request(
                        "Hanya satu file yang diizinkan per unggahan",
                    ));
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

    let (file_name, file_bytes) =
        file.ok_or_else(|| AppError::bad_request("File template RDM wajib dilampirkan"))?;
    let teaching_assignment_id =
        ta_id.ok_or_else(|| AppError::bad_request("teachingAssignmentId wajib diisi"))?;
    Ok(ParsedRdmUpload {
        file_name,
        file_bytes,
        teaching_assignment_id,
        item_ids: choose_item_ids(plain_ids, bracket_ids),
    })
}
