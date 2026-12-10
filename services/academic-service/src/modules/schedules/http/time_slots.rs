use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::modules::schedules::domain::time_slots::{
    CreateTimeSlotInput, TimeSlotDto, UpdateTimeSlotInput,
};
use crate::modules::schedules::use_cases::time_slots_uc;
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/time-slots",
    tag = "Time Slots",
    responses(
        (status = 200, body = PaginatedResponse<TimeSlotDto>),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_time_slots(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
) -> Result<PaginatedResponse<TimeSlotDto>, AppError> {
    assert_permissions(&user, &["time-slots.read"])?;
    let rows = time_slots_uc::list_slots(&state.pool).await?;
    let total = i64::try_from(rows.len()).unwrap_or(i64::MAX);
    Ok(PaginatedResponse::new(rows, total, 1, total.max(10)))
}

#[utoipa::path(
    get,
    path = "/time-slots/{id}",
    tag = "Time Slots",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<TimeSlotDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_time_slot(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<TimeSlotDto>, AppError> {
    assert_permissions(&user, &["time-slots.read"])?;
    Ok(ApiResponse::ok(
        time_slots_uc::get_slot(&state.pool, id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/time-slots",
    tag = "Time Slots",
    request_body = CreateTimeSlotInput,
    responses(
        (status = 201, body = ApiResponse<TimeSlotDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_time_slot(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<CreateTimeSlotInput>,
) -> Result<ApiResponse<TimeSlotDto>, AppError> {
    assert_permissions(&user, &["time-slots.create"])?;
    Ok(ApiResponse::created(
        time_slots_uc::create_slot(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/time-slots/{id}",
    tag = "Time Slots",
    params(("id" = Uuid, Path)),
    request_body = UpdateTimeSlotInput,
    responses(
        (status = 200, body = ApiResponse<TimeSlotDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_time_slot(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateTimeSlotInput>,
) -> Result<ApiResponse<TimeSlotDto>, AppError> {
    assert_permissions(&user, &["time-slots.update"])?;
    Ok(ApiResponse::ok(
        time_slots_uc::update_slot(&state.pool, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/time-slots/{id}",
    tag = "Time Slots",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Jam pelajaran berhasil dihapus"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_time_slot(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["time-slots.delete"])?;
    time_slots_uc::delete_slot(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
