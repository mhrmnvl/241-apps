use axum::extract::Multipart;
use axum::extract::multipart::Field;
use platform_core::error::AppError;
use platform_core::multipart::{MultipartFailure, UploadedFile, read_file_field};
use platform_core::pagination::SortOrder;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::activities::domain::{
    ActivityCategory, ActivityDocType, ActivitySortBy, ActivityStatus,
};
use crate::modules::activities::use_cases::documents::UploadActivityDocumentCommand;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListActivitiesQuery {
    pub category: Option<ActivityCategory>,
    pub semester_id: Option<Uuid>,
    pub status: Option<ActivityStatus>,
    pub search: Option<String>,
    pub sort_by: Option<ActivitySortBy>,
    pub sort_order: Option<SortOrder>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UploadActivityDocumentForm {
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
    pub doc_type: ActivityDocType,
    #[expect(
        dead_code,
        reason = "Used by utoipa OpenAPI multipart schema generation"
    )]
    pub title: String,
    #[expect(
        dead_code,
        reason = "Used by utoipa OpenAPI multipart schema generation"
    )]
    pub notes: Option<String>,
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
        MultipartFailure::Missing => AppError::bad_request("File dokumen wajib diunggah"),
        MultipartFailure::Duplicate => {
            AppError::bad_request("Hanya satu file dokumen yang diizinkan per unggahan")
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

pub(super) async fn parse_upload_activity_document_form(
    mut multipart: Multipart,
) -> Result<UploadActivityDocumentCommand, AppError> {
    let mut file_data: Option<UploadedFile> = None;
    let mut doc_type: Option<ActivityDocType> = None;
    let mut title: Option<String> = None;
    let mut notes: Option<String> = None;
    let mut sort_order: i32 = 0;

    while let Some(field) = multipart.next_field().await.map_err(upload_error)? {
        match field.name() {
            Some("file") => {
                if file_data.is_some() {
                    return Err(AppError::bad_request(
                        "Hanya satu file dokumen yang diizinkan per unggahan",
                    ));
                }
                file_data = Some(
                    read_file_field(field, "upload")
                        .await
                        .map_err(upload_error)?,
                );
            }
            Some("docType") => {
                doc_type = Some(ActivityDocType::parse_input(
                    &read_text_field(field).await?,
                )?);
            }
            Some("title") => title = Some(read_text_field(field).await?),
            Some("notes") => notes = Some(read_text_field(field).await?),
            Some("sortOrder") => sort_order = parse_sort_order(&read_text_field(field).await?)?,
            _ => {}
        }
    }

    let UploadedFile {
        name: file_name,
        bytes,
    } = file_data.ok_or_else(|| upload_error(MultipartFailure::Missing))?;
    let doc_type = doc_type.ok_or_else(|| AppError::bad_request("docType wajib diisi"))?;
    let title = title.ok_or_else(|| AppError::bad_request("Judul dokumen wajib diisi"))?;
    Ok(UploadActivityDocumentCommand {
        file_name,
        bytes,
        doc_type,
        title,
        notes,
        sort_order,
    })
}
