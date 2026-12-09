use axum::extract::Multipart;
use axum::extract::multipart::Field;
use axum::http::StatusCode;
use chrono::NaiveDate;
use platform_core::error::AppError;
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
    pub date_from: Option<NaiveDate>,
    pub date_to: Option<NaiveDate>,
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

fn map_multipart_err(err: &axum::extract::multipart::MultipartError) -> AppError {
    if err.status() == StatusCode::PAYLOAD_TOO_LARGE {
        return AppError::bad_request_code(
            "FILE_TOO_LARGE",
            "Ukuran file melebihi batas maksimal 10 MiB",
        );
    }
    AppError::bad_request(format!("Gagal membaca data multipart: {err}"))
}

async fn read_file_field(field: Field<'_>) -> Result<(String, Vec<u8>), AppError> {
    let file_name = field.file_name().unwrap_or("upload").to_owned();
    let bytes = field
        .bytes()
        .await
        .map_err(|err| map_multipart_err(&err))?
        .to_vec();
    Ok((file_name, bytes))
}

async fn read_text_field(field: Field<'_>) -> Result<String, AppError> {
    field.text().await.map_err(|err| map_multipart_err(&err))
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
    let mut file_data: Option<(String, Vec<u8>)> = None;
    let mut caption: Option<String> = None;
    let mut sort_order: i32 = 0;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|err| map_multipart_err(&err))?
    {
        match field.name() {
            Some("file") => {
                if file_data.is_some() {
                    return Err(AppError::bad_request(
                        "Hanya satu file bukti yang diizinkan per unggahan",
                    ));
                }
                file_data = Some(read_file_field(field).await?);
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

    let (file_name, bytes) =
        file_data.ok_or_else(|| AppError::bad_request("File bukti wajib diunggah"))?;
    Ok(UploadEvidenceCommand {
        file_name,
        bytes,
        caption,
        sort_order,
    })
}
