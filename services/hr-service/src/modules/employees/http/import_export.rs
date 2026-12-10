use axum::Json;
use axum::body::Body;
use axum::extract::multipart::{MultipartError, MultipartRejection};
use axum::extract::rejection::JsonRejection;
use axum::extract::{Multipart, Query, State};
use axum::http::header::{
    CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use utoipa::ToSchema;

use super::super::domain::{
    BulkImportEmployeesResponseDto, ExportEmployeesFilter, ResolveBulkImportConflictsDto,
    ResolveBulkImportResponseDto,
};
use super::super::use_cases;
use super::dto::ExportEmployeesQuery;
use crate::state::HrState;

const XLSX_MIME: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

#[derive(ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BulkImportEmployeesForm {
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}

fn xlsx_response(bytes: Vec<u8>, filename: &str) -> Response {
    let disposition = HeaderValue::from_str(&format!("attachment; filename=\"{filename}\""))
        .unwrap_or_else(|_| HeaderValue::from_static("attachment; filename=\"employees.xlsx\""));
    (
        StatusCode::OK,
        [
            (CONTENT_TYPE, HeaderValue::from_static(XLSX_MIME)),
            (CONTENT_DISPOSITION, disposition),
            (X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
            (CACHE_CONTROL, HeaderValue::from_static("private, no-store")),
        ],
        Body::from(bytes),
    )
        .into_response()
}

fn payload_too_large_response(message: String) -> Response {
    let status = StatusCode::PAYLOAD_TOO_LARGE;
    let body = ErrorEnvelope {
        status_code: status.as_u16(),
        code: Some("PAYLOAD_TOO_LARGE".to_owned()),
        message,
        error: None,
        data: None,
    };
    (status, Json(body)).into_response()
}

fn map_multipart_err(err: &MultipartError) -> AppError {
    if err.status() == StatusCode::PAYLOAD_TOO_LARGE {
        return AppError::bad_request_code(
            "FILE_TOO_LARGE",
            "Excel file exceeds maximum size of 5 MiB",
        );
    }
    AppError::bad_request_code(
        "INVALID_MULTIPART",
        format!("Invalid multipart upload: {err}"),
    )
}

async fn extract_xlsx_file(mut multipart: Multipart) -> Result<Vec<u8>, AppError> {
    let mut bytes: Option<Vec<u8>> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|err| map_multipart_err(&err))?
    {
        if field.name() == Some("file") {
            if bytes.is_some() {
                return Err(AppError::bad_request_code(
                    "INVALID_MULTIPART",
                    "Only one file field is allowed per upload",
                ));
            }
            let data = field.bytes().await.map_err(|err| map_multipart_err(&err))?;
            bytes = Some(data.to_vec());
        }
    }
    bytes.ok_or_else(|| AppError::bad_request_code("EMPTY_FILE", "Excel file is required"))
}

#[utoipa::path(
    get,
    path = "/employees/export",
    tag = "Employees",
    params(ExportEmployeesQuery),
    responses(
        (
            status = 200,
            description = "File Excel daftar pegawai (.xlsx)",
            content_type = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
        ),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_export_employees(
    user: AuthenticatedUser,
    State(state): State<HrState>,
    Query(query): Query<ExportEmployeesQuery>,
) -> Result<Response, AppError> {
    assert_permissions(&user, &["employees.read"])?;
    let filter = ExportEmployeesFilter::from(query);
    let bytes = use_cases::export::execute(&state, &filter).await?;
    Ok(xlsx_response(bytes, "employees.xlsx"))
}

#[utoipa::path(
    get,
    path = "/employees/import-template",
    tag = "Employees",
    responses(
        (
            status = 200,
            description = "Template Excel impor pegawai (.xlsx)",
            content_type = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
        ),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_import_template(
    user: AuthenticatedUser,
    State(state): State<HrState>,
) -> Result<Response, AppError> {
    assert_permissions(&user, &["employees.read"])?;
    let bytes = use_cases::import_template::execute(&state).await?;
    Ok(xlsx_response(bytes, "template_import_pegawai.xlsx"))
}

#[utoipa::path(
    post,
    path = "/employees/bulk-import",
    tag = "Employees",
    request_body(content = BulkImportEmployeesForm, content_type = "multipart/form-data"),
    responses(
        (status = 201, body = ApiResponse<BulkImportEmployeesResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_bulk_import(
    user: AuthenticatedUser,
    State(state): State<HrState>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<Response, AppError> {
    assert_permissions(&user, &["employees.create"])?;
    let multipart = multipart.map_err(|err| {
        AppError::bad_request_code(
            "INVALID_MULTIPART",
            format!("Invalid multipart upload: {err}"),
        )
    })?;
    let bytes = extract_xlsx_file(multipart).await?;
    let report = use_cases::bulk_import::execute(&state, &bytes).await?;
    let mut resp = ApiResponse::created(report).into_response();
    resp.headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    Ok(resp)
}

#[utoipa::path(
    post,
    path = "/employees/bulk-import/resolve",
    tag = "Employees",
    request_body = ResolveBulkImportConflictsDto,
    responses(
        (status = 201, body = ApiResponse<ResolveBulkImportResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_resolve_bulk_import(
    user: AuthenticatedUser,
    State(state): State<HrState>,
    body: Result<Json<ResolveBulkImportConflictsDto>, JsonRejection>,
) -> Result<Response, AppError> {
    assert_permissions(&user, &["employees.create", "employees.update"])?;
    let input = match body {
        Ok(Json(input)) => input,
        Err(err) if err.status() == StatusCode::PAYLOAD_TOO_LARGE => {
            return Ok(payload_too_large_response(err.body_text()));
        }
        Err(err) => return Err(AppError::bad_request(err.body_text())),
    };
    let report = use_cases::resolve_bulk_import::execute(&state, input).await?;
    Ok(ApiResponse::created(report).into_response())
}
