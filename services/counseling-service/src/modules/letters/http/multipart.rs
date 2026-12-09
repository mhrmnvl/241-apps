use axum::extract::Multipart;
use axum::extract::multipart::{Field, MultipartError};
use axum::http::StatusCode;
use platform_core::error::AppError;

use crate::modules::letters::use_cases::attachments::UploadLetterAttachmentCommand;

fn map_multipart_err(err: &MultipartError) -> AppError {
    if err.status() == StatusCode::PAYLOAD_TOO_LARGE {
        return AppError::bad_request_code(
            "FILE_TOO_LARGE",
            "Ukuran file melebihi batas maksimal unggahan",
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

fn parse_bool(raw: &str) -> Result<bool, AppError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        _ => Err(AppError::bad_request(
            "includeInPrint harus bernilai true atau false",
        )),
    }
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

pub(super) async fn parse_single_file(
    mut multipart: Multipart,
) -> Result<(String, Vec<u8>), AppError> {
    let mut file_data: Option<(String, Vec<u8>)> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|err| map_multipart_err(&err))?
    {
        if field.name() == Some("file") {
            if file_data.is_some() {
                return Err(AppError::bad_request(
                    "Hanya satu file yang diizinkan per unggahan",
                ));
            }
            file_data = Some(read_file_field(field).await?);
        }
    }
    file_data.ok_or_else(|| AppError::bad_request("File wajib diunggah"))
}

pub(super) async fn parse_upload_letter_attachment_form(
    mut multipart: Multipart,
) -> Result<UploadLetterAttachmentCommand, AppError> {
    let mut file_data: Option<(String, Vec<u8>)> = None;
    let mut label: Option<String> = None;
    let mut include_in_print = true;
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
                        "Hanya satu file lampiran yang diizinkan per unggahan",
                    ));
                }
                file_data = Some(read_file_field(field).await?);
            }
            Some("label") => label = Some(read_text_field(field).await?),
            Some("includeInPrint") => {
                include_in_print = parse_bool(&read_text_field(field).await?)?;
            }
            Some("sortOrder") => sort_order = parse_sort_order(&read_text_field(field).await?)?,
            _ => {}
        }
    }

    let (file_name, bytes) =
        file_data.ok_or_else(|| AppError::bad_request("File lampiran wajib diunggah"))?;
    Ok(UploadLetterAttachmentCommand {
        file_name,
        bytes,
        label,
        include_in_print,
        sort_order,
    })
}
