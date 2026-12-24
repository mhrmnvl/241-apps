use axum::extract::{Path, Query, State};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::super::use_cases;
use super::dto::{
    BulkNonWorkingDaysInput, CreateWorkPatternAssignmentInput, HolidayDto, ListAssignmentsQuery,
    ListNonWorkingDaysQuery, NonWorkingDayDto, NonWorkingDayImportDto, UpdateNonWorkingDayInput,
    WorkPatternAssignmentDto,
};
use crate::state::PresenceState;

pub(super) fn router() -> Router<PresenceState> {
    Router::new()
        .route(
            "/presence/work-pattern-assignments",
            get(handle_list_assignments).post(handle_assign_pattern),
        )
        .route(
            "/presence/non-working-days",
            get(handle_list_non_working_days),
        )
        .route(
            "/presence/non-working-days/{id}",
            patch(handle_update_non_working_day).delete(handle_delete_non_working_day),
        )
}

pub(super) fn bulk_router() -> Router<PresenceState> {
    Router::new().route(
        "/presence/non-working-days/bulk",
        post(handle_bulk_non_working_days),
    )
}

#[utoipa::path(
    get, path = "/presence/work-pattern-assignments", tag = "Work Patterns",
    params(ListAssignmentsQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<WorkPatternAssignmentDto>>),
        (status = 401, body = ErrorEnvelope), (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_assignments(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Query(query): Query<ListAssignmentsQuery>,
) -> Result<ApiResponse<Vec<WorkPatternAssignmentDto>>, AppError> {
    assert_permissions(&user, &["work-patterns.read"])?;
    Ok(ApiResponse::ok(
        use_cases::assignments::list(&state, query.user_id).await?,
    ))
}

#[utoipa::path(
    post, path = "/presence/work-pattern-assignments", tag = "Work Patterns",
    request_body = CreateWorkPatternAssignmentInput,
    responses(
        (status = 201, body = ApiResponse<WorkPatternAssignmentDto>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope), (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_assign_pattern(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Json(input): Json<CreateWorkPatternAssignmentInput>,
) -> Result<ApiResponse<WorkPatternAssignmentDto>, AppError> {
    assert_permissions(&user, &["work-patterns.create"])?;
    Ok(ApiResponse::created(
        use_cases::assignments::assign(&state, input).await?,
    ))
}

#[utoipa::path(
    get, path = "/presence/non-working-days", tag = "Non-Working Days",
    params(ListNonWorkingDaysQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<HolidayDto>>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope), (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_non_working_days(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Query(query): Query<ListNonWorkingDaysQuery>,
) -> Result<ApiResponse<Vec<HolidayDto>>, AppError> {
    assert_permissions(&user, &["non-working-days.read"])?;
    Ok(ApiResponse::ok(
        use_cases::holidays::list(&state, query).await?,
    ))
}

#[utoipa::path(
    post, path = "/presence/non-working-days/bulk", tag = "Non-Working Days",
    request_body = BulkNonWorkingDaysInput,
    responses(
        (status = 201, body = ApiResponse<NonWorkingDayImportDto>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_bulk_non_working_days(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Json(input): Json<BulkNonWorkingDaysInput>,
) -> Result<ApiResponse<NonWorkingDayImportDto>, AppError> {
    assert_permissions(&user, &["non-working-days.create"])?;
    Ok(ApiResponse::created(
        use_cases::holidays::bulk_import(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    patch, path = "/presence/non-working-days/{id}", tag = "Non-Working Days",
    params(("id" = Uuid, Path)), request_body = UpdateNonWorkingDayInput,
    responses(
        (status = 200, body = ApiResponse<NonWorkingDayDto>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope), (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_non_working_day(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateNonWorkingDayInput>,
) -> Result<ApiResponse<NonWorkingDayDto>, AppError> {
    assert_permissions(&user, &["non-working-days.update"])?;
    Ok(ApiResponse::ok(
        use_cases::holidays::update(&state.pool, id, input).await?,
    ))
}

#[utoipa::path(
    delete, path = "/presence/non-working-days/{id}", tag = "Non-Working Days",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<NonWorkingDayDto>),
        (status = 401, body = ErrorEnvelope), (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_non_working_day(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<NonWorkingDayDto>, AppError> {
    assert_permissions(&user, &["non-working-days.delete"])?;
    Ok(ApiResponse::ok(
        use_cases::holidays::soft_delete(&state.pool, id).await?,
    ))
}
