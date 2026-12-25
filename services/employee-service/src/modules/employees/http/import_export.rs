use axum::Json;
use axum::body::Body;
use axum::extract::multipart::MultipartRejection;
use axum::extract::{Multipart, Query, State};
use axum::http::header::{
    CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::multipart::{MultipartFailure, read_single_file};
use platform_core::response::ApiResponse;
use utoipa::ToSchema;

use super::super::domain::{
    BulkImportEmployeesResponseDto, ExportEmployeesFilter, READ_PERSONAL,
    ResolveBulkImportConflictsDto, ResolveBulkImportResponseDto,
};
use super::super::use_cases;
use super::dto::ExportEmployeesQuery;
use crate::shared::excel::parser::MAX_IMPORT_BYTES;
use crate::state::EmployeeState;

const XLSX_MIME: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

#[expect(dead_code, reason = "multipart schema for OpenAPI generation")]
#[derive(ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BulkImportEmployeesForm {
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

async fn extract_xlsx_file(multipart: Multipart) -> Result<Vec<u8>, AppError> {
    let file = read_single_file(multipart, "file", "upload")
        .await
        .map_err(|failure| failure.into_error(MAX_IMPORT_BYTES))?;
    Ok(file.bytes)
}

#[utoipa::path(
    get,
    path = "/employees/export",
    tag = "Employees",
    params(ExportEmployeesQuery),
    responses(
        (
            status = 200,
            description = "Employee list as an Excel file (.xlsx)",
            content_type = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
        ),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_export_employees(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
    Query(query): Query<ExportEmployeesQuery>,
) -> Result<Response, AppError> {
    assert_permissions(&user, &["employees.read", READ_PERSONAL])?;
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
            description = "Employee import template as an Excel file (.xlsx)",
            content_type = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
        ),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_import_template(
    user: AuthenticatedUser,
    State(state): State<EmployeeState>,
) -> Result<Response, AppError> {
    assert_permissions(&user, &["employees.read"])?;
    let bytes = use_cases::import_template::execute(&state).await?;
    Ok(xlsx_response(bytes, "employee_import_template.xlsx"))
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
    State(state): State<EmployeeState>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<Response, AppError> {
    assert_permissions(&user, &["employees.create"])?;
    let multipart =
        multipart.map_err(|err| MultipartFailure::from(err).into_error(MAX_IMPORT_BYTES))?;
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
    State(state): State<EmployeeState>,
    Json(input): Json<ResolveBulkImportConflictsDto>,
) -> Result<ApiResponse<ResolveBulkImportResponseDto>, AppError> {
    assert_permissions(&user, &["employees.create", "employees.update"])?;
    let report = use_cases::resolve_bulk_import::execute(&state, input).await?;
    Ok(ApiResponse::created(report))
}
