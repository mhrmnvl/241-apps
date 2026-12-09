use axum::body::Body;
use axum::extract::Multipart;
use axum::extract::multipart::{Field, MultipartError};
use axum::http::header::{
    CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use platform_core::error::AppError;
use platform_core::storage::{StoredObject, UploadPolicy, ValidatedUpload, validate_upload};

pub const MAX_UPLOAD_BYTES: usize = 5 * 1024 * 1024;

fn map_multipart_err(err: &MultipartError) -> AppError {
    if err.status() == StatusCode::PAYLOAD_TOO_LARGE {
        return AppError::bad_request_code(
            "FILE_TOO_LARGE",
            "Ukuran file melebihi batas maksimal 5 MB",
        );
    }
    AppError::bad_request_code(
        "INVALID_MULTIPART",
        format!("Gagal membaca data multipart: {err}"),
    )
}

async fn read_file_field(field: Field<'_>) -> Result<(String, Vec<u8>), AppError> {
    let file_name = field
        .file_name()
        .filter(|name| !name.trim().is_empty())
        .unwrap_or("upload")
        .to_owned();
    let bytes = field
        .bytes()
        .await
        .map_err(|err| map_multipart_err(&err))?
        .to_vec();
    Ok((file_name, bytes))
}

pub async fn extract_single_file(mut multipart: Multipart) -> Result<(String, Vec<u8>), AppError> {
    let mut file_data: Option<(String, Vec<u8>)> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|err| map_multipart_err(&err))?
    {
        if field.name() == Some("file") {
            if file_data.is_some() {
                return Err(AppError::bad_request_code(
                    "INVALID_MULTIPART",
                    "Hanya satu file yang diizinkan per unggahan",
                ));
            }
            file_data = Some(read_file_field(field).await?);
        }
    }
    file_data.ok_or_else(|| AppError::bad_request_code("EMPTY_FILE", "File upload wajib diisi"))
}

pub fn validate_image_upload(
    original_name: &str,
    bytes: Vec<u8>,
) -> Result<ValidatedUpload, AppError> {
    validate_upload(
        original_name,
        bytes,
        UploadPolicy {
            max_bytes: MAX_UPLOAD_BYTES,
            allow_documents: false,
        },
    )
}

pub fn validate_archive_upload(
    original_name: &str,
    bytes: Vec<u8>,
) -> Result<ValidatedUpload, AppError> {
    let validated = validate_upload(
        original_name,
        bytes,
        UploadPolicy {
            max_bytes: MAX_UPLOAD_BYTES,
            allow_documents: true,
        },
    )?;
    if matches!(
        validated.mime_type,
        "application/pdf" | "image/png" | "image/jpeg" | "image/webp"
    ) {
        Ok(validated)
    } else {
        Err(AppError::bad_request_code(
            "INVALID_FILE_TYPE",
            "Tipe file harus PDF, PNG, JPEG, atau WebP",
        ))
    }
}

fn sanitize_disposition_filename(raw: &str) -> String {
    let leaf = raw.rsplit(['/', '\\']).next().unwrap_or("");
    let mut cleaned: String = leaf
        .chars()
        .filter(|ch| (ch.is_ascii_graphic() || *ch == ' ') && !matches!(ch, '"' | '\\' | '/'))
        .collect();
    while cleaned.contains("..") {
        cleaned = cleaned.replace("..", ".");
    }
    let trimmed = cleaned.trim().trim_start_matches('.').trim();
    if trimmed.is_empty() {
        "download".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn content_type_header(content_type: &str) -> HeaderValue {
    HeaderValue::from_str(content_type)
        .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"))
}

fn content_length_header(len: usize) -> HeaderValue {
    HeaderValue::from_str(&len.to_string()).unwrap_or_else(|_| HeaderValue::from_static("0"))
}

pub fn inline_binary_response(obj: StoredObject) -> Response {
    let content_type = content_type_header(&obj.content_type);
    let content_length = content_length_header(obj.bytes.len());
    (
        StatusCode::OK,
        [
            (CONTENT_TYPE, content_type),
            (CONTENT_LENGTH, content_length),
            (X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
            (CACHE_CONTROL, HeaderValue::from_static("private, no-store")),
        ],
        Body::from(obj.bytes),
    )
        .into_response()
}

pub fn attachment_binary_response(obj: StoredObject, original_name: &str) -> Response {
    let content_type = content_type_header(&obj.content_type);
    let content_length = content_length_header(obj.bytes.len());
    let safe_name = sanitize_disposition_filename(original_name);
    let disposition = HeaderValue::from_str(&format!("attachment; filename=\"{safe_name}\""))
        .unwrap_or_else(|_| HeaderValue::from_static("attachment; filename=\"download\""));
    (
        StatusCode::OK,
        [
            (CONTENT_TYPE, content_type),
            (CONTENT_LENGTH, content_length),
            (CONTENT_DISPOSITION, disposition),
            (X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
            (CACHE_CONTROL, HeaderValue::from_static("private, no-store")),
        ],
        Body::from(obj.bytes),
    )
        .into_response()
}
