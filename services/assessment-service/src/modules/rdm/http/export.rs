use axum::body::Body;
use axum::extract::{Query, State};
use axum::http::header::{
    CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

use super::super::domain::RDM_XLSX_MIME;
use super::super::domain_naming::content_disposition_attachment;
use super::super::dtos::{DownloadRdmWorkbookQuery, RdmCandidatesQuery, RdmCandidatesResponseDto};
use super::super::use_cases::{candidates, download_workbook};
use crate::state::AssessmentState;

const HEADER_ITEMS_NOT_INCLUDED: HeaderName = HeaderName::from_static("x-rdm-items-not-included");

#[utoipa::path(
    get,
    path = "/assessment-items/rdm/candidates",
    tag = "RDM",
    params(RdmCandidatesQuery),
    responses(
        (status = 200, body = ApiResponse<RdmCandidatesResponseDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(super) async fn handle_candidates(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<RdmCandidatesQuery>,
) -> Result<ApiResponse<RdmCandidatesResponseDto>, AppError> {
    assert_permissions(&user, &["assessment-items.rdm"])?;
    Ok(ApiResponse::ok(
        candidates::execute(&state, &user, query.teaching_assignment_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/assessment-items/rdm/workbook",
    tag = "RDM",
    params(DownloadRdmWorkbookQuery),
    responses(
        (
            status = 200,
            description = "RDM-layout Excel workbook (.xlsx)",
            content_type = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            headers(
                ("Content-Disposition" = String, description = "RFC 5987 attachment filename"),
                ("X-Rdm-Items-Not-Included" = String, description = "Count of eligible items omitted past the sheet limit")
            )
        ),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(super) async fn handle_download_workbook(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<DownloadRdmWorkbookQuery>,
) -> Result<Response, AppError> {
    assert_permissions(&user, &["assessment-items.rdm"])?;
    let result =
        download_workbook::execute(&state, &user, query.teaching_assignment_id, query.kind).await?;
    let disposition = content_disposition_attachment(&result.file_name);
    let disp_value = HeaderValue::from_str(&disposition)
        .map_err(|e| AppError::internal(format!("invalid content-disposition: {e}")))?;

    let mut response = (
        StatusCode::OK,
        [
            (CONTENT_TYPE, HeaderValue::from_static(RDM_XLSX_MIME)),
            (CONTENT_DISPOSITION, disp_value),
            (X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")),
            (CACHE_CONTROL, HeaderValue::from_static("private, no-store")),
        ],
        Body::from(result.bytes),
    )
        .into_response();

    if result.items_not_included > 0 {
        let count_val = HeaderValue::from_str(&result.items_not_included.to_string())
            .map_err(|e| AppError::internal(format!("invalid header value: {e}")))?;
        response
            .headers_mut()
            .insert(HEADER_ITEMS_NOT_INCLUDED, count_val);
    }
    Ok(response)
}
