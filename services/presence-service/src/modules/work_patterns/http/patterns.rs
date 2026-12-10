use axum::extract::{Path, State};
use axum::routing::{get, patch, put};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::super::use_cases;
use super::dto::{
    CreateWorkPatternInput, ReplaceWorkPatternDaysInput, UpdateWorkPatternInput, WorkPatternDayDto,
    WorkPatternDto, WorkPatternWithDaysDto,
};
use crate::state::PresenceState;

pub(super) fn router() -> Router<PresenceState> {
    Router::new()
        .route(
            "/presence/work-patterns",
            get(handle_list_patterns).post(handle_create_pattern),
        )
        .route(
            "/presence/work-patterns/{id}",
            patch(handle_update_pattern).delete(handle_delete_pattern),
        )
        .route(
            "/presence/work-patterns/{id}/days",
            put(handle_replace_pattern_days),
        )
}

#[utoipa::path(
    get, path = "/presence/work-patterns", tag = "Work Patterns",
    responses(
        (status = 200, body = ApiResponse<Vec<WorkPatternWithDaysDto>>),
        (status = 401, body = ErrorEnvelope), (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_patterns(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
) -> Result<ApiResponse<Vec<WorkPatternWithDaysDto>>, AppError> {
    assert_permissions(&user, &["work-patterns.read"])?;
    Ok(ApiResponse::ok(
        use_cases::patterns::list(&state.pool).await?,
    ))
}

#[utoipa::path(
    post, path = "/presence/work-patterns", tag = "Work Patterns",
    request_body = CreateWorkPatternInput,
    responses(
        (status = 201, body = ApiResponse<WorkPatternDto>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope), (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_pattern(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Json(input): Json<CreateWorkPatternInput>,
) -> Result<ApiResponse<WorkPatternDto>, AppError> {
    assert_permissions(&user, &["work-patterns.create"])?;
    Ok(ApiResponse::created(
        use_cases::patterns::create(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    patch, path = "/presence/work-patterns/{id}", tag = "Work Patterns",
    params(("id" = Uuid, Path)), request_body = UpdateWorkPatternInput,
    responses(
        (status = 200, body = ApiResponse<WorkPatternDto>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope), (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_pattern(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateWorkPatternInput>,
) -> Result<ApiResponse<WorkPatternDto>, AppError> {
    assert_permissions(&user, &["work-patterns.update"])?;
    Ok(ApiResponse::ok(
        use_cases::patterns::update(&state.pool, id, input).await?,
    ))
}

#[utoipa::path(
    delete, path = "/presence/work-patterns/{id}", tag = "Work Patterns",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<WorkPatternDto>),
        (status = 401, body = ErrorEnvelope), (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope), (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_pattern(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<WorkPatternDto>, AppError> {
    assert_permissions(&user, &["work-patterns.delete"])?;
    Ok(ApiResponse::ok(
        use_cases::patterns::soft_delete(&state.pool, id).await?,
    ))
}

#[utoipa::path(
    put, path = "/presence/work-patterns/{id}/days", tag = "Work Patterns",
    params(("id" = Uuid, Path)), request_body = ReplaceWorkPatternDaysInput,
    responses(
        (status = 200, body = ApiResponse<Vec<WorkPatternDayDto>>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope), (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_replace_pattern_days(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Path(id): Path<Uuid>,
    Json(input): Json<ReplaceWorkPatternDaysInput>,
) -> Result<ApiResponse<Vec<WorkPatternDayDto>>, AppError> {
    assert_permissions(&user, &["work-patterns.update"])?;
    Ok(ApiResponse::ok(
        use_cases::patterns::replace_days(&state.pool, id, input).await?,
    ))
}
