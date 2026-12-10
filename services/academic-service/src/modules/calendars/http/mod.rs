mod dto;
mod handlers;

use axum::Router;
use axum::routing::{delete, get};
use utoipa::OpenApi;

use crate::modules::calendars::domain::{CreateAcademicCalendarInput, UpdateAcademicCalendarInput};
use crate::modules::calendars::dtos::{
    AcademicCalendarDto, CalendarAcademicYearRefDto, CalendarClassroomRefDto,
    CalendarSemesterRefDto, CalendarSemesterTypeRefDto, CalendarTypeRefDto,
};
use crate::modules::calendars::http::dto::BulkDeleteAcademicCalendarsRequest;
use crate::state::AcademicState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::handle_list_academic_calendars,
        handlers::handle_get_academic_calendar,
        handlers::handle_create_academic_calendar,
        handlers::handle_update_academic_calendar,
        handlers::handle_bulk_delete_academic_calendars,
        handlers::handle_delete_academic_calendar,
    ),
    components(schemas(
        CalendarAcademicYearRefDto,
        CalendarSemesterTypeRefDto,
        CalendarSemesterRefDto,
        CalendarTypeRefDto,
        CalendarClassroomRefDto,
        AcademicCalendarDto,
        CreateAcademicCalendarInput,
        UpdateAcademicCalendarInput,
        BulkDeleteAcademicCalendarsRequest,
    ))
)]
pub(crate) struct CalendarsApi;

pub(crate) fn router() -> Router<AcademicState> {
    Router::new()
        .route(
            "/academic-calendars",
            get(handlers::handle_list_academic_calendars)
                .post(handlers::handle_create_academic_calendar),
        )
        .route(
            "/academic-calendars/bulk",
            delete(handlers::handle_bulk_delete_academic_calendars),
        )
        .route(
            "/academic-calendars/{id}",
            get(handlers::handle_get_academic_calendar)
                .patch(handlers::handle_update_academic_calendar)
                .delete(handlers::handle_delete_academic_calendar),
        )
}
