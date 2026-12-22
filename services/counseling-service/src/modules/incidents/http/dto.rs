use axum::extract::Multipart;
use axum::extract::multipart::Field;
use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::multipart::{MultipartFailure, UploadedFile, read_file_field};
use platform_core::pagination::SortOrder;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::ethics::EthicsSeverity;
use crate::modules::incidents::domain::{IncidentKind, IncidentSortBy, IncidentStatus};
use crate::modules::incidents::use_cases::upload_evidence::UploadEvidenceCommand;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListIncidentsQuery {
    pub kind: Option<IncidentKind>,
    pub student_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub severity: Option<EthicsSeverity>,
    pub status: Option<IncidentStatus>,
    pub date_from: Option<Date>,
    pub date_to: Option<Date>,
    pub search: Option<String>,
    pub sort_by: Option<IncidentSortBy>,
    pub sort_order: Option<SortOrder>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UploadEvidenceForm {
    #[schema(value_type = String, format = Binary)]
    #[expect(
        dead_code,
        reason = "Used by utoipa OpenAPI multipart schema generation"
    )]
    pub file: Vec<u8>,
    #[expect(
        dead_code,
        reason = "Used by utoipa OpenAPI multipart schema generation"
    )]
    pub caption: Option<String>,
    #[expect(
        dead_code,
        reason = "Used by utoipa OpenAPI multipart schema generation"
    )]
    pub sort_order: Option<i32>,
}

fn upload_error(failure: impl Into<MultipartFailure>) -> AppError {
    match failure.into() {
        MultipartFailure::TooLarge => AppError::bad_request_code(
            "FILE_TOO_LARGE",
            "Ukuran file melebihi batas maksimal 10 MiB",
        ),
        MultipartFailure::Invalid(err) => {
            AppError::bad_request(format!("Gagal membaca data multipart: {err}"))
        }
        MultipartFailure::Missing => AppError::bad_request("File bukti wajib diunggah"),
        MultipartFailure::Duplicate => {
            AppError::bad_request("Hanya satu file bukti yang diizinkan per unggahan")
        }
    }
}

async fn read_text_field(field: Field<'_>) -> Result<String, AppError> {
    field.text().await.map_err(upload_error)
}

fn parse_sort_order(raw: &str) -> Result<i32, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(0);
    }
    trimmed
        .parse::<i32>()
        .map_err(|_| AppError::bad_request("sortOrder harus berupa bilangan bulat"))
}

pub(super) async fn parse_upload_evidence_form(
    mut multipart: Multipart,
) -> Result<UploadEvidenceCommand, AppError> {
    let mut file_data: Option<UploadedFile> = None;
    let mut caption: Option<String> = None;
    let mut sort_order: i32 = 0;

    while let Some(field) = multipart.next_field().await.map_err(upload_error)? {
        match field.name() {
            Some("file") => {
                if file_data.is_some() {
                    return Err(AppError::bad_request(
                        "Hanya satu file bukti yang diizinkan per unggahan",
                    ));
                }
                file_data = Some(
                    read_file_field(field, "upload")
                        .await
                        .map_err(upload_error)?,
                );
            }
            Some("caption") => {
                caption = Some(read_text_field(field).await?);
            }
            Some("sortOrder") => {
                sort_order = parse_sort_order(&read_text_field(field).await?)?;
            }
            _ => {}
        }
    }

    let UploadedFile {
        name: file_name,
        bytes,
    } = file_data.ok_or_else(|| upload_error(MultipartFailure::Missing))?;
    Ok(UploadEvidenceCommand {
        file_name,
        bytes,
        caption,
        sort_order,
    })
}
