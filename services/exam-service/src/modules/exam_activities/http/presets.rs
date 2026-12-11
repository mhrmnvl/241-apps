use axum::Json;
use axum::extract::{Path, State};
use platform_core::access_control::{assert_any_permission, assert_permissions};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::ErrorEnvelope;
use platform_core::response::ApiResponse;

use crate::error::ExamError;
use crate::modules::exam_activities::dtos::{ExamPolicyPresetDto, UpdateActivityPolicyRequest};
use crate::modules::exam_activities::use_cases;
use crate::shared::policy::ExamType;
use crate::state::ExamState;

const PRESET_READ_PERMS: &[&str] = &[
    "exam-schedules.read",
    "exam-schedules.manage",
    "exam-schedules.manage-all",
    "exam-settings.manage",
];

#[utoipa::path(
    get,
    path = "/exam-policy-presets",
    tag = "Exam Policy Presets",
    summary = "List the default enforcement policy presets",
    responses(
        (status = 200, body = ApiResponse<Vec<ExamPolicyPresetDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_presets(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
) -> Result<ApiResponse<Vec<ExamPolicyPresetDto>>, ExamError> {
    assert_any_permission(&user, PRESET_READ_PERMS)?;
    let presets = use_cases::list_presets(&state).await?;
    Ok(ApiResponse::ok(
        presets.into_iter().map(ExamPolicyPresetDto::from).collect(),
    ))
}

#[utoipa::path(
    patch,
    path = "/exam-policy-presets/{type}",
    tag = "Exam Policy Presets",
    summary = "Update one policy preset",
    params(("type" = ExamType, Path)),
    request_body = UpdateActivityPolicyRequest,
    responses(
        (status = 200, body = ApiResponse<ExamPolicyPresetDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_preset(
    user: AuthenticatedUser,
    State(state): State<ExamState>,
    Path(exam_type): Path<String>,
    Json(req): Json<UpdateActivityPolicyRequest>,
) -> Result<ApiResponse<ExamPolicyPresetDto>, ExamError> {
    assert_permissions(&user, &["exam-settings.manage"])?;
    let actor_id = user.user_uuid()?;
    let updated = use_cases::update_preset(&state, actor_id, &exam_type, req).await?;
    Ok(ApiResponse::ok(ExamPolicyPresetDto::from(updated)))
}
