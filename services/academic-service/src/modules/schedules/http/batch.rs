use axum::Json;
use axum::extract::{Path, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::schedules::domain::schedule_dto::BatchScheduleResultDto;
use crate::modules::schedules::domain::schedule_inputs::BatchUpsertScheduleInput;
use crate::modules::schedules::use_cases::batch;
use crate::state::AcademicState;

#[utoipa::path(
    put,
    path = "/schedules/by-classroom/{classroomId}/batch",
    tag = "Schedules",
    params(("classroomId" = Uuid, Path)),
    request_body = BatchUpsertScheduleInput,
    responses(
        (status = 200, body = ApiResponse<BatchScheduleResultDto>),
        (status = 404),
        (status = 409),
        (status = 503)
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
        batch::batch_upsert(&state, classroom_id, input).await?,
    ))
}
