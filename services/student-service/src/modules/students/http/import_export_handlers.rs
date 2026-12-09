use axum::Json;
use axum::body::Body;
use axum::extract::multipart::MultipartError;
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

use crate::modules::students::http::dto::parse_optional_uuid;
use crate::modules::students::http::import_export_dto::{
    BulkImportStudentsResponseDto, BulkImportUploadForm, ExportStudentsQuery,
    ResolveBulkImportConflictsDto, ResolveBulkImportResponseDto,
};
use crate::modules::students::use_cases::export_students::ExportStudentsFilter;
use crate::modules::students::use_cases::{
    bulk_import, export_students, import_template, resolve_bulk_import,
};
use crate::state::StudentState;

const XLSX_CONTENT_TYPE: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
const EXPORT_DISPOSITION: &str = "attachment; filename=\"students.xlsx\"";
const TEMPLATE_DISPOSITION: &str = "attachment; filename=\"template_import_siswa.xlsx\"";

#[utoipa::path(
    get,
    path = "/students/export",
    tag = "Students",
    params(ExportStudentsQuery),
    responses(
        (status = 200, description = "Excel file (.xlsx) containing exported students", content_type = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_export_students(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Query(query): Query<ExportStudentsQuery>,
) -> Result<Response, AppError> {
    assert_permissions(&user, &["students.read"])?;
    let filter = ExportStudentsFilter {
        search: query.search,
        classroom_id: parse_optional_uuid(query.classroom_id.as_deref(), "classroomId")?,
        is_active: query.is_active,
    };
    let bytes = export_students::execute(&state, &filter).await?;
    Ok(xlsx_response(bytes, EXPORT_DISPOSITION))
}

#[utoipa::path(
    get,
    path = "/students/import-template",
    tag = "Students",
    responses(
        (status = 200, description = "Blank Excel import template (.xlsx) for students", content_type = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_import_template(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
) -> Result<Response, AppError> {
    assert_permissions(&user, &["students.read"])?;
    let bytes = import_template::execute(&state).await?;
    Ok(xlsx_response(bytes, TEMPLATE_DISPOSITION))
}

#[utoipa::path(
    post,
    path = "/students/bulk-import",
    tag = "Students",
    request_body(content = BulkImportUploadForm, content_type = "multipart/form-data"),
    responses(
        (status = 201, body = ApiResponse<BulkImportStudentsResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_bulk_import(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    multipart: Multipart,
) -> Result<ApiResponse<BulkImportStudentsResponseDto>, AppError> {
    assert_permissions(&user, &["students.create"])?;
    let bytes = extract_import_file(multipart).await?;
    let result = bulk_import::execute(&state, &bytes).await?;
    Ok(ApiResponse::created(result))
}

#[utoipa::path(
    post,
    path = "/students/bulk-import/resolve",
    tag = "Students",
    request_body = ResolveBulkImportConflictsDto,
    responses(
        (status = 201, body = ApiResponse<ResolveBulkImportResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_resolve_bulk_import(
    user: AuthenticatedUser,
    State(state): State<StudentState>,
    Json(input): Json<ResolveBulkImportConflictsDto>,
) -> Result<ApiResponse<ResolveBulkImportResponseDto>, AppError> {
    assert_permissions(&user, &["students.create", "students.update"])?;
    let result = resolve_bulk_import::execute(&state, input).await?;
    Ok(ApiResponse::created(result))
}

fn xlsx_response(bytes: Vec<u8>, disposition: &'static str) -> Response {
    (
        StatusCode::OK,
        [
            (CONTENT_TYPE, HeaderValue::from_static(XLSX_CONTENT_TYPE)),
            (CONTENT_DISPOSITION, HeaderValue::from_static(disposition)),
            (X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
            (CACHE_CONTROL, HeaderValue::from_static("private, no-store")),
        ],
        Body::from(bytes),
    )
        .into_response()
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
        format!("Gagal membaca data multipart: {err}"),
    )
}

async fn extract_import_file(mut multipart: Multipart) -> Result<Vec<u8>, AppError> {
    let mut file_bytes: Option<Vec<u8>> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|err| map_multipart_err(&err))?
    {
        if field.name() == Some("file") {
            if file_bytes.is_some() {
                return Err(AppError::bad_request_code(
                    "INVALID_MULTIPART",
                    "Hanya satu file yang diizinkan per unggahan",
                ));
            }
            let bytes = field
                .bytes()
                .await
                .map_err(|err| map_multipart_err(&err))?
                .to_vec();
            file_bytes = Some(bytes);
        }
    }
    file_bytes.ok_or_else(|| AppError::bad_request_code("EMPTY_FILE", "File upload wajib diisi"))
}
