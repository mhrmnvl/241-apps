use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::dto::{BulkDeleteAcademicCalendarsRequest, ListAcademicCalendarsQuery};
use crate::modules::calendars::domain::{CreateAcademicCalendarInput, UpdateAcademicCalendarInput};
use crate::modules::calendars::dtos::{AcademicCalendarDto, CalendarListFilter};
use crate::modules::calendars::use_cases::{bulk_delete, crud};
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/academic-calendars",
    tag = "Academic Calendar",
    params(ListAcademicCalendarsQuery),
    responses(
        (status = 200, body = PaginatedResponse<AcademicCalendarDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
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
    .normalize();
    let filter = CalendarListFilter {
        academic_year: query.academic_year_id,
        semester: query.semester_id,
        calendar_type: query.type_id,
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
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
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
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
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
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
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
    delete,
    path = "/academic-calendars/bulk",
    tag = "Academic Calendar",
    request_body = BulkDeleteAcademicCalendarsRequest,
    responses(
        (status = 204, description = "Entri kalender akademik berhasil dihapus"),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_bulk_delete_academic_calendars(
    user: AuthenticatedUser,
    State(state): State<AcademicState>,
    Json(req): Json<BulkDeleteAcademicCalendarsRequest>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["academic-calendars.delete"])?;
    bulk_delete::bulk_delete(&state.pool, &req.ids).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/academic-calendars/{id}",
    tag = "Academic Calendar",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Entri kalender akademik berhasil dihapus"),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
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
