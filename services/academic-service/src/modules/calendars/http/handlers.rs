use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::pagination::PaginationParams;
use service_kit::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::dto::{
    BulkDeleteAcademicCalendarsRequest, ListAcademicCalendarsQuery,
    SetAcademicCalendarsPublicRequest,
};
use crate::modules::calendars::domain::{CreateAcademicCalendarInput, UpdateAcademicCalendarInput};
use crate::modules::calendars::dto::{AcademicCalendarDto, CalendarListFilter};
use crate::modules::calendars::use_cases::{bulk, crud};
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/academic-calendars",
    tag = "Academic Calendar",
    params(ListAcademicCalendarsQuery),
    responses(
        (status = 200, body = PaginatedResponse<AcademicCalendarDto>),
    )
)]
pub(crate) async fn handle_list_academic_calendars(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Query(query): Query<ListAcademicCalendarsQuery>,
) -> Result<PaginatedResponse<AcademicCalendarDto>, AppError> {
    assert_permissions(&user, &["academic-calendars.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = CalendarListFilter {
        academic_year: query.academic_year_id,
        semester: query.semester_id,
        calendar_type: query.type_id,
        is_public: query.is_public,
    };
    let res = crud::list_paged(&state.pool, &filter, page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get,
    path = "/academic-calendars/{id}",
    tag = "Academic Calendar",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<AcademicCalendarDto>),
        (status = 404)
    )
)]
pub(crate) async fn handle_get_academic_calendar(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<AcademicCalendarDto>, AppError> {
    assert_permissions(&user, &["academic-calendars.read"])?;
    Ok(ApiResponse::ok(crud::get_by_id(&state.pool, id).await?))
}

#[utoipa::path(
    post,
    path = "/academic-calendars",
    tag = "Academic Calendar",
    request_body = CreateAcademicCalendarInput,
    responses(
        (status = 201, body = ApiResponse<AcademicCalendarDto>),
        (status = 404)
    )
)]
pub(crate) async fn handle_create_academic_calendar(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(input): Json<CreateAcademicCalendarInput>,
) -> Result<ApiResponse<AcademicCalendarDto>, AppError> {
    assert_permissions(&user, &["academic-calendars.create"])?;
    Ok(ApiResponse::created(
        crud::create(&state.pool, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/academic-calendars/{id}",
    tag = "Academic Calendar",
    params(("id" = Uuid, Path)),
    request_body = UpdateAcademicCalendarInput,
    responses(
        (status = 200, body = ApiResponse<AcademicCalendarDto>),
        (status = 404)
    )
)]
pub(crate) async fn handle_update_academic_calendar(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateAcademicCalendarInput>,
) -> Result<ApiResponse<AcademicCalendarDto>, AppError> {
    assert_permissions(&user, &["academic-calendars.update"])?;
    Ok(ApiResponse::ok(crud::update(&state.pool, id, input).await?))
}

#[utoipa::path(
    patch,
    path = "/academic-calendars/bulk",
    tag = "Academic Calendar",
    request_body = SetAcademicCalendarsPublicRequest,
    responses(
        (status = 204, description = "Mark for the public site saved on every entry"),
        (status = 404)
    )
)]
pub(crate) async fn handle_set_academic_calendars_public(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(req): Json<SetAcademicCalendarsPublicRequest>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["academic-calendars.update"])?;
    bulk::set_public(&state.pool, &req.ids, req.is_public).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/academic-calendars/bulk",
    tag = "Academic Calendar",
    request_body = BulkDeleteAcademicCalendarsRequest,
    responses(
        (status = 204, description = "Calendar entry deleted"),
        (status = 404)
    )
)]
pub(crate) async fn handle_bulk_delete_academic_calendars(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(req): Json<BulkDeleteAcademicCalendarsRequest>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["academic-calendars.delete"])?;
    bulk::delete(&state.pool, &req.ids).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/academic-calendars/{id}",
    tag = "Academic Calendar",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Calendar entry deleted"),
        (status = 404)
    )
)]
pub(crate) async fn handle_delete_academic_calendar(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["academic-calendars.delete"])?;
    crud::delete(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
