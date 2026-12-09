use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::schedules::domain::time_slots::{
    CreateTimeSlotTypeInput, TimeSlotTypeDto, UpdateTimeSlotTypeInput,
};
use crate::modules::schedules::use_cases::time_slots_uc;
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/time-slots/types",
    tag = "Time Slots",
    responses(
        (status = 200, body = ApiResponse<Vec<TimeSlotTypeDto>>),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_time_slot_types(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
) -> Result<ApiResponse<Vec<TimeSlotTypeDto>>, AppError> {
    assert_permissions(&user, &["time-slots.read"])?;
    Ok(ApiResponse::ok(
        time_slots_uc::list_types(&state.pool).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/time-slots/types",
    tag = "Time Slots",
    request_body = CreateTimeSlotTypeInput,
    responses(
        (status = 201, body = ApiResponse<TimeSlotTypeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_time_slot_type(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<CreateTimeSlotTypeInput>,
) -> Result<ApiResponse<TimeSlotTypeDto>, AppError> {
    assert_permissions(&user, &["time-slots.create"])?;
    Ok(ApiResponse::created(
        time_slots_uc::create_type(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/time-slots/types/{id}",
    tag = "Time Slots",
    params(("id" = Uuid, Path)),
    request_body = UpdateTimeSlotTypeInput,
    responses(
        (status = 200, body = ApiResponse<TimeSlotTypeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_time_slot_type(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateTimeSlotTypeInput>,
) -> Result<ApiResponse<TimeSlotTypeDto>, AppError> {
    assert_permissions(&user, &["time-slots.update"])?;
    Ok(ApiResponse::ok(
        time_slots_uc::update_type(&state.pool, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/time-slots/types/{id}",
    tag = "Time Slots",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Tipe jam pelajaran berhasil dihapus"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_time_slot_type(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["time-slots.delete"])?;
    time_slots_uc::delete_type(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
