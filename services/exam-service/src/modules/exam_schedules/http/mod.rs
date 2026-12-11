mod makeups;
mod schedules;

use axum::Router;
use axum::routing::{delete, get, post};
use utoipa::OpenApi;

use crate::modules::exam_activities::ExamDeliveryMode;
use crate::modules::exam_schedules::domain::{
    ExamScheduleKind, ExamScheduleStatus, MakeupReason, MakeupRefusal, ParticipantStatus,
};
use crate::modules::exam_schedules::dtos::{
    AbsenteeDto, AccessCodeDto, AddParticipantsRequest, CreateExamScheduleRequest,
    CreateMakeupRequest, ExamScheduleDto, MakeupParticipantRequest, ParticipantDto,
    UpdateExamScheduleRequest,
};
use crate::shared::policy::{ExamCategory, ExamType};
use crate::state::ExamState;

#[derive(OpenApi)]
#[openapi(
    paths(
        schedules::handle_list_schedules,
        schedules::handle_create_schedule,
        schedules::handle_get_schedule,
        schedules::handle_update_schedule,
        schedules::handle_cancel_schedule,
        schedules::handle_get_access_code,
        schedules::handle_rotate_access_code,
        makeups::handle_list_absentees,
        makeups::handle_create_makeup,
        makeups::handle_get_participants,
        makeups::handle_add_participants,
        makeups::handle_remove_participant
    ),
    components(schemas(
        ExamType,
        ExamCategory,
        ExamDeliveryMode,
        ExamScheduleStatus,
        ExamScheduleKind,
        MakeupReason,
        MakeupRefusal,
        ParticipantStatus,
        CreateExamScheduleRequest,
        UpdateExamScheduleRequest,
        MakeupParticipantRequest,
        CreateMakeupRequest,
        AddParticipantsRequest,
        ExamScheduleDto,
        AccessCodeDto,
        AbsenteeDto,
        ParticipantDto
    ))
)]
pub struct ExamSchedulesApi;

pub fn router() -> Router<ExamState> {
    Router::new()
        .route(
            "/exam-schedules",
            get(schedules::handle_list_schedules).post(schedules::handle_create_schedule),
        )
        .route(
            "/exam-schedules/{id}",
            get(schedules::handle_get_schedule).patch(schedules::handle_update_schedule),
        )
        .route(
            "/exam-schedules/{id}/cancel",
            post(schedules::handle_cancel_schedule),
        )
        .route(
            "/exam-schedules/{id}/access-code",
            get(schedules::handle_get_access_code),
        )
        .route(
            "/exam-schedules/{id}/access-code/rotate",
            post(schedules::handle_rotate_access_code),
        )
        .route(
            "/exam-schedules/{id}/absentees",
            get(makeups::handle_list_absentees),
        )
        .route(
            "/exam-schedules/{id}/makeups",
            post(makeups::handle_create_makeup),
        )
        .route(
            "/exam-schedules/{id}/participants",
            get(makeups::handle_get_participants).post(makeups::handle_add_participants),
        )
        .route(
            "/exam-schedules/{id}/participants/{studentId}",
            delete(makeups::handle_remove_participant),
        )
}
