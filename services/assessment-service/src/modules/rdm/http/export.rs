use axum::extract::{Query, State};
use axum::http::{HeaderName, HeaderValue};
use axum::response::Response;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

use super::super::domain::RDM_XLSX_MIME;
use super::super::dtos::{DownloadRdmWorkbookQuery, RdmCandidatesQuery, RdmCandidatesResponseDto};
use super::super::use_cases::{candidates, download_workbook};
use crate::shared::attachment::attachment;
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
    let mut response = attachment(result.bytes, RDM_XLSX_MIME, &result.file_name)?;

    if result.items_not_included > 0 {
        let count_val = HeaderValue::from_str(&result.items_not_included.to_string())
            .map_err(|e| AppError::internal(format!("invalid header value: {e}")))?;
        response
            .headers_mut()
            .insert(HEADER_ITEMS_NOT_INCLUDED, count_val);
    }
    Ok(response)
}
