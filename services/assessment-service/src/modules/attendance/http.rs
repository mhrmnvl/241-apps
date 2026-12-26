use axum::Router;
use axum::routing::{get, post};
use utoipa::OpenApi;

use super::dto::{
    AttendanceBulkResultDto, AttendanceClassroomDto, AttendanceClassroomRefDto, AttendanceDto,
    AttendanceEnrollmentDto, AttendanceRecapDto, AttendanceScheduleDto, AttendanceStudentRefDto,
    AttendanceSubjectRefDto, AttendanceSuggestedStatus, AttendanceSuggestionItemDto,
    AttendanceSuggestionsDto, AttendanceTeachingAssignmentDto, AttendanceTrendDto,
    AttendanceUserDto, AttendanceUserProfileDto, ClassAttendanceRecapDto,
};
use super::http_crud;
use super::http_dto::{BulkAttendanceRecordRequest, BulkUpsertAttendanceRequest};
use super::http_reports;
use crate::shared::types::AttendanceStatus;
use crate::state::AssessmentState;

#[derive(OpenApi)]
#[openapi(
    paths(
        http_crud::handle_list_attendances,
        http_crud::handle_list_my_attendances,
        http_crud::handle_get_attendance,
        http_crud::handle_list_classrooms,
        http_reports::handle_bulk_upsert,
        http_reports::handle_recap,
        http_reports::handle_trend,
        http_reports::handle_suggestions,
    ),
    components(schemas(
        AttendanceStatus,
        AttendanceSubjectRefDto,
        AttendanceClassroomRefDto,
        AttendanceClassroomDto,
        AttendanceTeachingAssignmentDto,
        AttendanceScheduleDto,
        AttendanceUserProfileDto,
        AttendanceUserDto,
        AttendanceStudentRefDto,
        AttendanceEnrollmentDto,
        AttendanceDto,
        AttendanceBulkResultDto,
        AttendanceRecapDto,
        ClassAttendanceRecapDto,
        AttendanceTrendDto,
        AttendanceSuggestedStatus,
        AttendanceSuggestionItemDto,
        AttendanceSuggestionsDto,
        BulkAttendanceRecordRequest,
        BulkUpsertAttendanceRequest,
    ))
)]
pub(crate) struct AttendanceApi;

pub(crate) fn router() -> Router<AssessmentState> {
    Router::new()
        .route("/attendances", get(http_crud::handle_list_attendances))
        .route(
            "/attendances/me",
            get(http_crud::handle_list_my_attendances),
        )
        .route(
            "/attendances/classrooms",
            get(http_crud::handle_list_classrooms),
        )
        .route("/attendances/{id}", get(http_crud::handle_get_attendance))
}

pub(crate) fn bulk_router() -> Router<AssessmentState> {
    Router::new()
        .route("/attendances/bulk", post(http_reports::handle_bulk_upsert))
        .route("/attendances/recap", get(http_reports::handle_recap))
        .route("/attendances/recap/trend", get(http_reports::handle_trend))
        .route(
            "/attendances/suggestions",
            get(http_reports::handle_suggestions),
        )
}
