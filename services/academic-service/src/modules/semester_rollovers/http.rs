use axum::extract::State;
use axum::routing::post;
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::audit;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use utoipa::OpenApi;

use super::domain::{RolloverCountsDto, RolloverSemesterInput, RolloverSummaryDto};
use super::use_cases;
use crate::state::AcademicState;

#[derive(OpenApi)]
#[openapi(
    paths(handle_rollover_semester),
    components(schemas(RolloverSemesterInput, RolloverCountsDto, RolloverSummaryDto))
)]
pub(crate) struct SemesterRolloversApi;

pub(crate) fn router() -> Router<AcademicState> {
    Router::new().route("/semester-rollovers", post(handle_rollover_semester))
}

#[utoipa::path(
    post,
    path = "/semester-rollovers",
    tag = "Semester Rollovers",
    request_body = RolloverSemesterInput,
    responses(
        (status = 201, body = ApiResponse<RolloverSummaryDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_rollover_semester(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<RolloverSemesterInput>,
) -> Result<ApiResponse<RolloverSummaryDto>, AppError> {
    assert_permissions(&user, &["semesters.create"])?;
    let target_id = input.target_semester_id;
    let summary = use_cases::execute(&state, input).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "semesters.rollover",
        Some(target_id.to_string()),
        None,
    )
    .await;
    Ok(ApiResponse::created(summary))
}
