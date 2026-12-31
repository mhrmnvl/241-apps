mod dto;
mod handlers;
mod holidays;

use axum::Router;
use axum::routing::{get, patch};
use utoipa::OpenApi;

use crate::modules::calendars::domain::{CreateAcademicCalendarInput, UpdateAcademicCalendarInput};
use crate::modules::calendars::dto::{
    AcademicCalendarDto, CalendarAcademicYearRefDto, CalendarClassroomRefDto,
    CalendarSemesterRefDto, CalendarSemesterTypeRefDto, CalendarTypeRefDto, SchoolHolidayDto,
};
use crate::modules::calendars::http::dto::{
    BulkDeleteAcademicCalendarsRequest, SetAcademicCalendarsPublicRequest,
};
use crate::state::AcademicState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::handle_list_academic_calendars,
        holidays::handle_list_school_holidays,
        handlers::handle_get_academic_calendar,
        handlers::handle_create_academic_calendar,
        handlers::handle_update_academic_calendar,
        handlers::handle_set_academic_calendars_public,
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
        SchoolHolidayDto,
        CreateAcademicCalendarInput,
        UpdateAcademicCalendarInput,
        BulkDeleteAcademicCalendarsRequest,
        SetAcademicCalendarsPublicRequest,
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
            "/academic-calendars/holidays",
            get(holidays::handle_list_school_holidays),
        )
        .route(
            "/academic-calendars/bulk",
            patch(handlers::handle_set_academic_calendars_public)
                .delete(handlers::handle_bulk_delete_academic_calendars),
        )
        .route(
            "/academic-calendars/{id}",
            get(handlers::handle_get_academic_calendar)
                .patch(handlers::handle_update_academic_calendar)
                .delete(handlers::handle_delete_academic_calendar),
        )
}
