use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};
use serde::Deserialize;
use utoipa::{IntoParams, OpenApi};
use uuid::Uuid;

use super::domain::{CalendarTypeDto, CreateCalendarTypeInput, UpdateCalendarTypeInput};
use super::use_cases;
use crate::state::AcademicState;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListCalendarTypesQuery {
    pub search: Option<String>,
    pub is_active: Option<bool>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(OpenApi)]
#[openapi(
    paths(
        handle_list_calendar_types,
        handle_get_calendar_type,
        handle_create_calendar_type,
        handle_update_calendar_type,
        handle_delete_calendar_type,
    ),
    components(schemas(CalendarTypeDto, CreateCalendarTypeInput, UpdateCalendarTypeInput,))
)]
pub(crate) struct CalendarTypesApi;

pub(crate) fn router() -> Router<AcademicState> {
    Router::new()
        .route(
            "/academic-calendar-types",
            get(handle_list_calendar_types).post(handle_create_calendar_type),
        )
        .route(
            "/academic-calendar-types/{id}",
            get(handle_get_calendar_type)
                .patch(handle_update_calendar_type)
                .delete(handle_delete_calendar_type),
        )
}

#[utoipa::path(
    get,
    path = "/academic-calendar-types",
    tag = "Academic Calendar Types",
    params(ListCalendarTypesQuery),
    responses(
        (status = 200, body = PaginatedResponse<CalendarTypeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_calendar_types(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Query(query): Query<ListCalendarTypesQuery>,
) -> Result<PaginatedResponse<CalendarTypeDto>, AppError> {
    assert_permissions(&user, &["academic-calendar-types.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .normalize();
    let res =
        use_cases::list_paged(&state.pool, query.search.as_deref(), query.is_active, page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/academic-calendar-types/{id}",
    tag = "Academic Calendar Types",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<CalendarTypeDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_calendar_type(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<CalendarTypeDto>, AppError> {
    assert_permissions(&user, &["academic-calendar-types.read"])?;
    Ok(ApiResponse::ok(
        use_cases::get_by_id(&state.pool, id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/academic-calendar-types",
    tag = "Academic Calendar Types",
    request_body = CreateCalendarTypeInput,
    responses(
        (status = 201, body = ApiResponse<CalendarTypeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_calendar_type(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<CreateCalendarTypeInput>,
) -> Result<ApiResponse<CalendarTypeDto>, AppError> {
    assert_permissions(&user, &["academic-calendar-types.create"])?;
    Ok(ApiResponse::created(
        use_cases::create(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/academic-calendar-types/{id}",
    tag = "Academic Calendar Types",
    params(("id" = Uuid, Path)),
    request_body = UpdateCalendarTypeInput,
    responses(
        (status = 200, body = ApiResponse<CalendarTypeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_calendar_type(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateCalendarTypeInput>,
) -> Result<ApiResponse<CalendarTypeDto>, AppError> {
    assert_permissions(&user, &["academic-calendar-types.update"])?;
    Ok(ApiResponse::ok(
        use_cases::update(&state.pool, id, input).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/academic-calendar-types/{id}",
    tag = "Academic Calendar Types",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Tipe kalender akademik berhasil dihapus"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_calendar_type(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["academic-calendar-types.delete"])?;
    use_cases::delete(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
