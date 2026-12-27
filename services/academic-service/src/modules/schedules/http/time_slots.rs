use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::modules::schedules::domain::time_slots::{
    CreateTimeSlotInput, SaveTimeSlotsRequest, TimeSlotDto, UpdateTimeSlotInput,
};
use crate::modules::schedules::use_cases::{save_time_slots, time_slots};
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/time-slots",
    tag = "Time Slots",
    responses(
        (status = 200, body = PaginatedResponse<TimeSlotDto>),
    )
)]
pub(crate) async fn handle_list_time_slots(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
) -> Result<PaginatedResponse<TimeSlotDto>, AppError> {
    assert_permissions(&user, &["time-slots.read"])?;
    let rows = time_slots::list_slots(&state.pool).await?;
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
        (status = 404)
    )
)]
pub(crate) async fn handle_get_time_slot(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<TimeSlotDto>, AppError> {
    assert_permissions(&user, &["time-slots.read"])?;
    Ok(ApiResponse::ok(
        time_slots::get_slot(&state.pool, id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/time-slots",
    tag = "Time Slots",
    request_body = CreateTimeSlotInput,
    responses(
        (status = 201, body = ApiResponse<TimeSlotDto>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_create_time_slot(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<CreateTimeSlotInput>,
) -> Result<ApiResponse<TimeSlotDto>, AppError> {
    assert_permissions(&user, &["time-slots.create"])?;
    Ok(ApiResponse::created(
        time_slots::create_slot(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/time-slots",
    tag = "Time Slots",
    request_body = SaveTimeSlotsRequest,
    responses(
        (status = 200, body = ApiResponse<Vec<TimeSlotDto>>),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_save_time_slots(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<SaveTimeSlotsRequest>,
) -> Result<ApiResponse<Vec<TimeSlotDto>>, AppError> {
    if input.slots.iter().any(|slot| slot.id.is_none()) {
        assert_permissions(&user, &["time-slots.create"])?;
    }
    if input.slots.iter().any(|slot| slot.id.is_some()) {
        assert_permissions(&user, &["time-slots.update"])?;
    }
    Ok(ApiResponse::ok(
        save_time_slots::execute(&state.pool, input).await?,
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
        (status = 404),
        (status = 409)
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
        time_slots::update_slot(&state.pool, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/time-slots/{id}",
    tag = "Time Slots",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Time slot deleted"),
        (status = 404),
        (status = 409)
    )
)]
pub(crate) async fn handle_delete_time_slot(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["time-slots.delete"])?;
    time_slots::delete_slot(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
