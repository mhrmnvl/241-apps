use axum::extract::{Multipart, State};
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::audit;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use serde_json::json;

use super::super::dto::{
    RdmFillResponseDto, RdmFillUploadForm, RdmImportPreviewDto, RdmImportResponseDto,
    RdmImportUploadForm,
};
use super::super::use_cases::fill_template::{self, FillRdmTemplateInput};
use super::super::use_cases::import_workbook;
use super::upload::extract_rdm_upload;
use crate::state::AssessmentState;

#[utoipa::path(
    post,
    path = "/assessment-items/rdm/fill",
    tag = "RDM",
    request_body(content = RdmFillUploadForm, content_type = "multipart/form-data"),
    responses(
        (status = 200, body = ApiResponse<RdmFillResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(super) async fn handle_fill(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    multipart: Multipart,
) -> Result<ApiResponse<RdmFillResponseDto>, AppError> {
    assert_permissions(&user, &["assessment-items.rdm"])?;
    let upload = extract_rdm_upload(multipart, true).await?;
    let result = fill_template::execute(
        &state,
        &user,
        FillRdmTemplateInput {
            teaching_assignment_id: upload.teaching_assignment_id,
            file_bytes: upload.file_bytes,
            original_file_name: upload.file_name,
            item_ids: upload.item_ids,
        },
    )
    .await?;
    Ok(ApiResponse::ok(result))
}

#[utoipa::path(
    post,
    path = "/assessment-items/rdm/import/preview",
    tag = "RDM",
    request_body(content = RdmImportUploadForm, content_type = "multipart/form-data"),
    responses(
        (status = 200, body = ApiResponse<RdmImportPreviewDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(super) async fn handle_import_preview(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    multipart: Multipart,
) -> Result<ApiResponse<RdmImportPreviewDto>, AppError> {
    assert_permissions(&user, &["assessment-items.rdm"])?;
    let upload = extract_rdm_upload(multipart, false).await?;
    let preview = import_workbook::preview(
        &state,
        &user,
        upload.teaching_assignment_id,
        &upload.file_bytes,
    )
    .await?;
    Ok(ApiResponse::ok(preview))
}

#[utoipa::path(
    post,
    path = "/assessment-items/rdm/import",
    tag = "RDM",
    request_body(content = RdmImportUploadForm, content_type = "multipart/form-data"),
    responses(
        (status = 200, body = ApiResponse<RdmImportResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(super) async fn handle_import_confirm(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    multipart: Multipart,
) -> Result<ApiResponse<RdmImportResponseDto>, AppError> {
    assert_permissions(&user, &["assessment-items.rdm"])?;
    let upload = extract_rdm_upload(multipart, false).await?;
    let result = import_workbook::confirm(
        &state,
        &user,
        upload.teaching_assignment_id,
        &upload.file_bytes,
    )
    .await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "student-scores.import-rdm",
        Some(upload.teaching_assignment_id.to_string()),
        Some(json!({ "count": result.scores_written })),
    )
    .await;
    Ok(ApiResponse::ok(result))
}
