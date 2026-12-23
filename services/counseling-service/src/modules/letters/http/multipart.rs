use axum::extract::Multipart;
use axum::extract::multipart::Field;
use platform_core::error::AppError;
use platform_core::multipart::{UploadedFile, read_file_field, read_single_file};

use crate::modules::attachments::upload_error;
use crate::modules::letters::use_cases::attachments::UploadLetterAttachmentCommand;

async fn read_text_field(field: Field<'_>) -> Result<String, AppError> {
    field.text().await.map_err(upload_error)
}

fn parse_bool(raw: &str) -> Result<bool, AppError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        _ => Err(AppError::bad_request("FIELD_INVALID").with("field", "includeInPrint")),
    }
}

fn parse_sort_order(raw: &str) -> Result<i32, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(0);
    }
    trimmed
        .parse::<i32>()
        .map_err(|_| AppError::bad_request("FIELD_INVALID").with("field", "sortOrder"))
}

pub(super) async fn parse_single_file(multipart: Multipart) -> Result<(String, Vec<u8>), AppError> {
    let file = read_single_file(multipart, "file", "upload")
        .await
        .map_err(upload_error)?;
    Ok((file.name, file.bytes))
}

pub(super) async fn parse_upload_letter_attachment_form(
    mut multipart: Multipart,
) -> Result<UploadLetterAttachmentCommand, AppError> {
    let mut file_data: Option<UploadedFile> = None;
    let mut label: Option<String> = None;
    let mut include_in_print = true;
    let mut sort_order: i32 = 0;

    while let Some(field) = multipart.next_field().await.map_err(upload_error)? {
        match field.name() {
            Some("file") => {
                if file_data.is_some() {
                    return Err(AppError::bad_request("MULTIPLE_FILES"));
                }
                file_data = Some(
                    read_file_field(field, "upload")
                        .await
                        .map_err(upload_error)?,
                );
            }
            Some("label") => label = Some(read_text_field(field).await?),
            Some("includeInPrint") => {
                include_in_print = parse_bool(&read_text_field(field).await?)?;
            }
            Some("sortOrder") => sort_order = parse_sort_order(&read_text_field(field).await?)?,
            _ => {}
        }
    }

    let UploadedFile {
        name: file_name,
        bytes,
    } = file_data.ok_or_else(|| AppError::bad_request("EMPTY_FILE"))?;
    Ok(UploadLetterAttachmentCommand {
        file_name,
        bytes,
        label,
        include_in_print,
        sort_order,
    })
}
