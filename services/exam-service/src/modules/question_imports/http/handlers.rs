use std::collections::HashMap;

use axum::body::Body;
use axum::extract::multipart::MultipartRejection;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Multipart, Query, State};
use axum::http::header::{
    CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::question_imports::dtos::{
    ImportPreviewDto, ImportPreviewForm, ImportQuestionsForm, ImportResultDto, ImportTemplateQuery,
};
use crate::modules::question_imports::use_cases::{self, ImportInput, ImportPreview, ImportResult};
use crate::shared::multipart::extract_file_and_fields;
use crate::shared::upload_magic::IMPORT_MAX_BYTES;
use crate::state::ExamState;

const FILE_TOO_LARGE_MSG: &str = "Ukuran berkas maksimal 10 MB";
const FILE_REQUIRED_MSG: &str = "Berkas wajib dilampirkan";

fn map_multipart_rejection(err: &MultipartRejection) -> ExamError {
    if err.status() == StatusCode::PAYLOAD_TOO_LARGE {
        return ExamError::payload_too_large(FILE_TOO_LARGE_MSG);
    }
    ExamError::bad_request_code(
        "INVALID_MULTIPART",
        format!("Data multipart tidak valid: {err}"),
    )
}

fn parse_package_id(fields: &HashMap<String, String>) -> Result<Uuid, ExamError> {
    let raw = fields.get("packageId").map_or("", String::as_str).trim();
    Uuid::parse_str(raw).map_err(|_| ExamError::bad_request("packageId tidak valid"))
}

fn parse_confirm_duplicates(fields: &HashMap<String, String>) -> Result<bool, ExamError> {
    let Some(raw) = fields.get("confirmDuplicates") else {
        return Ok(false);
    };
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "false" | "0" => Ok(false),
        "true" | "1" => Ok(true),
        _ => Err(ExamError::bad_request("confirmDuplicates tidak valid")),
    }
}

impl From<ImportPreview> for ImportPreviewDto {
    fn from(value: ImportPreview) -> Self {
        Self {
            identity: value.identity.into(),
            author_name: value.author_name,
            counts: value.counts.into(),
            points: value.points.into(),
            total_points: value.total_points,
            total: value.total,
            errors: value.errors.into_iter().map(Into::into).collect(),
            warnings: value.warnings,
            duplicate_rows: value.duplicate_rows,
            can_save: value.can_save,
        }
    }
}

impl From<ImportResult> for ImportResultDto {
    fn from(value: ImportResult) -> Self {
        Self {
            created: value.created,
            question_ids: value.question_ids,
            errors: value.errors.into_iter().map(Into::into).collect(),
        }
    }
}

#[utoipa::path(
    get,
    path = "/exam-imports/template",
    tag = "Exam Imports",
    summary = "Download the Excel or Word import template",
    params(ImportTemplateQuery),
    responses(
        (status = 200, description = "The template file", content_type = "application/octet-stream"),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_download_template(
    user: AuthenticatedUser,
    query: Result<Query<ImportTemplateQuery>, QueryRejection>,
) -> Result<Response, ExamError> {
    assert_permissions(&user, &["exam-questions.create"])?;
    let Query(params) =
        query.map_err(|_| ExamError::bad_request("Parameter template tidak valid"))?;
    let counts = params.resolve_counts()?;
    let tpl = use_cases::get_template(params.format.into(), params.layout.map(Into::into), counts)
        .await?;
    let content_type = HeaderValue::from_static(tpl.content_type);
    let content_length = HeaderValue::from(tpl.bytes.len());
    let disposition = HeaderValue::from_str(&format!("attachment; filename=\"{}\"", tpl.file_name))
        .unwrap_or_else(|_| HeaderValue::from_static("attachment"));
    Ok((
        StatusCode::OK,
        [
            (CONTENT_TYPE, content_type),
            (CONTENT_LENGTH, content_length),
            (CONTENT_DISPOSITION, disposition),
            (X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
        ],
        Body::from(tpl.bytes),
    )
        .into_response())
}

#[utoipa::path(
    post,
    path = "/exam-imports",
    tag = "Exam Imports",
    summary = "Import questions from the version 2 table template (xlsx or docx)",
    request_body(content = ImportQuestionsForm, content_type = "multipart/form-data"),
    responses(
        (status = 200, body = ApiResponse<ImportResultDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_import_questions(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<ApiResponse<ImportResultDto>, ExamError> {
    assert_permissions(&user, &["exam-questions.create"])?;
    let multipart = multipart.map_err(|err| map_multipart_rejection(&err))?;
    let (file, fields) = extract_file_and_fields(
        multipart,
        IMPORT_MAX_BYTES,
        FILE_TOO_LARGE_MSG,
        FILE_REQUIRED_MSG,
    )
    .await?;
    let package_id = parse_package_id(&fields)?;
    let confirm_duplicates = parse_confirm_duplicates(&fields)?;
    let result = use_cases::execute_import(
        &state,
        &user,
        ImportInput {
            bytes: file.bytes,
            file_name: file.file_name,
            package_id,
            confirm_duplicates,
        },
    )
    .await?;
    Ok(ApiResponse::ok(ImportResultDto::from(result)))
}

#[utoipa::path(
    post,
    path = "/exam-imports/preview",
    tag = "Exam Imports",
    summary = "Preview a version 2 table template file without saving anything",
    request_body(content = ImportPreviewForm, content_type = "multipart/form-data"),
    responses(
        (status = 200, body = ApiResponse<ImportPreviewDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_preview_import(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<ApiResponse<ImportPreviewDto>, ExamError> {
    assert_permissions(&user, &["exam-questions.create"])?;
    let multipart = multipart.map_err(|err| map_multipart_rejection(&err))?;
    let (file, fields) = extract_file_and_fields(
        multipart,
        IMPORT_MAX_BYTES,
        FILE_TOO_LARGE_MSG,
        FILE_REQUIRED_MSG,
    )
    .await?;
    let package_id = parse_package_id(&fields)?;
    let preview = use_cases::preview_import(
        &state,
        &user,
        ImportInput {
            bytes: file.bytes,
            file_name: file.file_name,
            package_id,
            confirm_duplicates: false,
        },
    )
    .await?;
    Ok(ApiResponse::ok(ImportPreviewDto::from(preview)))
}
