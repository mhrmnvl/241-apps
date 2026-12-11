use axum::Json;
use axum::extract::{Path, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_activities::dtos::{
    ExamActivityDto, UpdateActivityAutoStatusRequest, UpdateActivityPolicyRequest,
    UpdateActivityStatusRequest,
};
use crate::modules::exam_activities::use_cases;
use crate::state::ExamState;

#[utoipa::path(
    patch,
    path = "/exam-activities/{id}",
    tag = "Exam Activities",
    summary = "Change the status of an activity",
    params(("id" = Uuid, Path)),
    request_body = UpdateActivityStatusRequest,
    responses(
        (status = 200, body = ApiResponse<ExamActivityDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 422, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_status(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateActivityStatusRequest>,
) -> Result<ApiResponse<ExamActivityDto>, ExamError> {
    assert_permissions(&user, &["exam-schedules.manage"])?;
    let updated = use_cases::update_activity_status(&state, &user, id, req.status).await?;
    Ok(ApiResponse::ok(ExamActivityDto::from(updated)))
}

#[utoipa::path(
    patch,
    path = "/exam-activities/{id}/auto-status",
    tag = "Exam Activities",
    summary = "Switch automatic opening and closing",
    params(("id" = Uuid, Path)),
    request_body = UpdateActivityAutoStatusRequest,
    responses(
        (status = 200, body = ApiResponse<ExamActivityDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_auto_status(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateActivityAutoStatusRequest>,
) -> Result<ApiResponse<ExamActivityDto>, ExamError> {
    assert_permissions(&user, &["exam-schedules.manage"])?;
    let updated = use_cases::update_auto_status(&state, &user, id, req.auto_status).await?;
    Ok(ApiResponse::ok(ExamActivityDto::from(updated)))
}

#[utoipa::path(
    patch,
    path = "/exam-activities/{id}/policy",
    tag = "Exam Activities",
    summary = "Change the enforcement policy of an activity",
    params(("id" = Uuid, Path)),
    request_body = UpdateActivityPolicyRequest,
    responses(
        (status = 200, body = ApiResponse<ExamActivityDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_policy(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateActivityPolicyRequest>,
) -> Result<ApiResponse<ExamActivityDto>, ExamError> {
    assert_permissions(&user, &["exam-schedules.manage-all"])?;
    let actor_id = user.user_uuid()?;
    let updated = use_cases::update_policy(&state, actor_id, id, req).await?;
    Ok(ApiResponse::ok(ExamActivityDto::from(updated)))
}

#[utoipa::path(
    post,
    path = "/exam-activities/{id}/token/rotate",
    operation_id = "rotate_activity_token",
    tag = "Exam Activities",
    summary = "Invalidate the previous access code of an activity",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<ExamActivityDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_rotate_token(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ExamActivityDto>, ExamError> {
    assert_permissions(&user, &["exam-schedules.manage-all"])?;
    let actor_id = user.user_uuid()?;
    let updated = use_cases::rotate_token(&state, actor_id, id).await?;
    Ok(ApiResponse::ok(ExamActivityDto::from(updated)))
}
