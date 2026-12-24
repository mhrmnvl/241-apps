use axum::Json;
use axum::extract::{Path, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::schedules::domain::schedule_dtos::BatchScheduleResultDto;
use crate::modules::schedules::domain::schedule_inputs::BatchUpsertScheduleInput;
use crate::modules::schedules::use_cases::batch_uc;
use crate::state::AcademicState;

#[utoipa::path(
    put,
    path = "/schedules/by-classroom/{classroomId}/batch",
    tag = "Schedules",
    params(("classroomId" = Uuid, Path)),
    request_body = BatchUpsertScheduleInput,
    responses(
        (status = 200, body = ApiResponse<BatchScheduleResultDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_batch_upsert_schedules(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(classroom_id): Path<Uuid>,
    Json(input): Json<BatchUpsertScheduleInput>,
) -> Result<ApiResponse<BatchScheduleResultDto>, AppError> {
    assert_permissions(&user, &["schedules.update"])?;
    Ok(ApiResponse::ok(
        batch_uc::batch_upsert(&state, classroom_id, input).await?,
    ))
}
