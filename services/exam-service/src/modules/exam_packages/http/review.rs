use axum::Json;
use axum::extract::{Path, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_packages::dtos::{
    AdjustPackageItemKeyRequest, AdjustedPackageItemKeyDto, ApproveExamPackageRequest,
    ExamPackageDetailDto, ReturnExamPackageRequest,
};
use crate::modules::exam_packages::use_cases;
use crate::state::ExamState;

#[utoipa::path(
    post,
    path = "/exam-packages/{id}/submit",
    tag = "Exam Packages",
    summary = "Submit a package for review",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<ExamPackageDetailDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_submit_package(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ExamPackageDetailDto>, ExamError> {
    assert_permissions(&user, &["exam-packages.update"])?;
    let updated = use_cases::submit_package(&state, &user, id).await?;
    Ok(ApiResponse::ok(ExamPackageDetailDto::from(updated)))
}

#[utoipa::path(
    post,
    path = "/exam-packages/{id}/approve",
    tag = "Exam Packages",
    summary = "Approve a submitted package",
    params(("id" = Uuid, Path)),
    request_body = ApproveExamPackageRequest,
    responses(
        (status = 200, body = ApiResponse<ExamPackageDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_approve_package(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<ApproveExamPackageRequest>,
) -> Result<ApiResponse<ExamPackageDetailDto>, ExamError> {
    assert_permissions(&user, &["exam-questions.approve"])?;
    let updated = use_cases::approve_package(&state, &user, id, req).await?;
    Ok(ApiResponse::ok(ExamPackageDetailDto::from(updated)))
}

#[utoipa::path(
    post,
    path = "/exam-packages/{id}/return",
    tag = "Exam Packages",
    summary = "Return a submitted package with a note and notes on questions",
    params(("id" = Uuid, Path)),
    request_body = ReturnExamPackageRequest,
    responses(
        (status = 200, body = ApiResponse<ExamPackageDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_return_package(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<ReturnExamPackageRequest>,
) -> Result<ApiResponse<ExamPackageDetailDto>, ExamError> {
    assert_permissions(&user, &["exam-questions.approve"])?;
    let updated = use_cases::return_package(&state, &user, id, req).await?;
    Ok(ApiResponse::ok(ExamPackageDetailDto::from(updated)))
}

#[utoipa::path(
    post,
    path = "/exam-packages/{id}/items/{itemId}/adjust-key",
    tag = "Exam Packages",
    summary = "Mark a question as a bonus or replace its key, then rescore finished sessions",
    params(
        ("id" = Uuid, Path),
        ("itemId" = Uuid, Path, description = "ExamPackageItem.id; a question id is still accepted")
    ),
    request_body = AdjustPackageItemKeyRequest,
    responses(
        (status = 200, body = ApiResponse<AdjustedPackageItemKeyDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_adjust_item_key(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path((id, item_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<AdjustPackageItemKeyRequest>,
) -> Result<ApiResponse<AdjustedPackageItemKeyDto>, ExamError> {
    assert_permissions(&user, &["exam-packages.adjust-key"])?;
    let adjusted = use_cases::adjust_item_key(&state, &user, id, item_id, req).await?;
    Ok(ApiResponse::ok(AdjustedPackageItemKeyDto::from(adjusted)))
}
