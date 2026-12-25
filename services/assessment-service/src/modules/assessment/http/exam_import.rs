use axum::Json;
use axum::extract::{Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::audit;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use serde_json::json;

use super::dto::{ExamItemImportRequest, ExamItemImportTitlesQuery};
use crate::modules::assessment::models_scores::{
    ExamItemImportPreviewDto, ExamItemImportResultDto, ExamItemImportTitlesDto,
};
use crate::modules::assessment::use_cases::exam_import;
use crate::state::AssessmentState;

#[utoipa::path(
    get,
    path = "/exam-item-imports/titles",
    tag = "Assessment Items",
    params(ExamItemImportTitlesQuery),
    responses(
        (status = 200, body = ApiResponse<ExamItemImportTitlesDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_titles(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<ExamItemImportTitlesQuery>,
) -> Result<ApiResponse<ExamItemImportTitlesDto>, AppError> {
    assert_permissions(&user, &["exam-scores.read"])?;
    let titles = exam_import::list_titles(&state, query.teaching_assignment_id, &user).await?;
    Ok(ApiResponse::ok(ExamItemImportTitlesDto { titles }))
}

#[utoipa::path(
    post,
    path = "/exam-item-imports/preview",
    tag = "Assessment Items",
    request_body = ExamItemImportRequest,
    responses(
        (status = 200, body = ApiResponse<ExamItemImportPreviewDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_preview_import(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Json(body): Json<ExamItemImportRequest>,
) -> Result<ApiResponse<ExamItemImportPreviewDto>, AppError> {
    assert_permissions(&user, &["exam-scores.read"])?;
    let preview =
        exam_import::preview_import(&state, body.teaching_assignment_id, &body.exam_title, &user)
            .await?;
    Ok(ApiResponse::ok(preview))
}

#[utoipa::path(
    post,
    path = "/exam-item-imports/apply",
    tag = "Assessment Items",
    request_body = ExamItemImportRequest,
    responses(
        (status = 200, body = ApiResponse<ExamItemImportResultDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_apply_import(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Json(body): Json<ExamItemImportRequest>,
) -> Result<ApiResponse<ExamItemImportResultDto>, AppError> {
    assert_permissions(&user, &["assessment-items.create", "student-scores.create"])?;
    let result =
        exam_import::apply_import(&state, body.teaching_assignment_id, &body.exam_title, &user)
            .await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "student-scores.import-exam",
        Some(result.assessment_item_id.to_string()),
        Some(
            json!({ "count": result.applied, "teachingAssignmentId": body.teaching_assignment_id }),
        ),
    )
    .await;
    Ok(ApiResponse::ok(result))
}
