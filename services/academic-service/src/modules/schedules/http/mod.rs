mod batch;
mod dto;
mod internal;
mod schedules;
mod time_slot_types;
mod time_slots;

use axum::Router;
use axum::routing::{get, patch, post, put};
use utoipa::OpenApi;

use crate::modules::schedules::domain::schedule_dto::{
    BatchScheduleResultDto, MySchedulesDto, ScheduleClassroomRefDto, ScheduleDto,
    ScheduleGradeRefDto, ScheduleRefDto, ScheduleSubjectRefDto, ScheduleTeachingAssignmentDto,
    ScheduleTimeSlotRefDto, TimetableLessonDto,
};
use crate::modules::schedules::domain::schedule_inputs::{
    BatchScheduleLessonInput, BatchUpsertScheduleInput,
};
use crate::modules::schedules::domain::time_slots::{
    CreateTimeSlotInput, CreateTimeSlotTypeInput, TimeSlotDto, TimeSlotTypeDto,
    UpdateTimeSlotInput, UpdateTimeSlotTypeInput,
};
use crate::modules::schedules::http::dto::ScheduleIdsRequest;
use crate::shared::day::Day;
use crate::shared::person_refs::{EmployeePersonRef, UserProfileNameDto, UserRefDto};
use crate::state::AcademicState;

#[derive(OpenApi)]
#[openapi(
    paths(
        time_slots::handle_list_time_slots,
        time_slots::handle_get_time_slot,
        time_slots::handle_create_time_slot,
        time_slots::handle_save_time_slots,
        time_slots::handle_update_time_slot,
        time_slots::handle_delete_time_slot,
        time_slot_types::handle_list_time_slot_types,
        time_slot_types::handle_create_time_slot_type,
        time_slot_types::handle_update_time_slot_type,
        time_slot_types::handle_delete_time_slot_type,
        schedules::handle_list_schedules,
        schedules::handle_get_my_schedules,
        schedules::handle_list_classroom_schedules,
        schedules::handle_get_schedule,
        batch::handle_batch_upsert_schedules,
        internal::handle_list_by_ids,
        internal::handle_list_lessons,
    ),
    components(schemas(
        Day,
        UserProfileNameDto,
        UserRefDto,
        EmployeePersonRef,
        TimeSlotTypeDto,
        TimeSlotDto,
        CreateTimeSlotTypeInput,
        UpdateTimeSlotTypeInput,
        CreateTimeSlotInput,
        UpdateTimeSlotInput,
        ScheduleSubjectRefDto,
        ScheduleGradeRefDto,
        ScheduleClassroomRefDto,
        ScheduleTeachingAssignmentDto,
        ScheduleTimeSlotRefDto,
        ScheduleDto,
        MySchedulesDto,
        BatchScheduleResultDto,
        ScheduleRefDto,
        TimetableLessonDto,
        BatchScheduleLessonInput,
        BatchUpsertScheduleInput,
        ScheduleIdsRequest,
    ))
)]
pub(crate) struct SchedulesApi;

pub(crate) fn router() -> Router<AcademicState> {
    Router::new()
        .route(
            "/time-slots",
            get(time_slots::handle_list_time_slots)
                .post(time_slots::handle_create_time_slot)
                .put(time_slots::handle_save_time_slots),
        )
        .route(
            "/time-slots/types",
            get(time_slot_types::handle_list_time_slot_types)
                .post(time_slot_types::handle_create_time_slot_type),
        )
        .route(
            "/time-slots/types/{id}",
            patch(time_slot_types::handle_update_time_slot_type)
                .delete(time_slot_types::handle_delete_time_slot_type),
        )
        .route(
            "/time-slots/{id}",
            get(time_slots::handle_get_time_slot)
                .patch(time_slots::handle_update_time_slot)
                .delete(time_slots::handle_delete_time_slot),
        )
        .route("/schedules", get(schedules::handle_list_schedules))
        .route("/schedules/me", get(schedules::handle_get_my_schedules))
        .route("/schedules/by-ids", post(internal::handle_list_by_ids))
        .route("/schedules/lessons", get(internal::handle_list_lessons))
        .route(
            "/schedules/by-classroom/{classroomId}",
            get(schedules::handle_list_classroom_schedules),
        )
        .route("/schedules/{id}", get(schedules::handle_get_schedule))
}

pub(crate) fn batch_router() -> Router<AcademicState> {
    Router::new().route(
        "/schedules/by-classroom/{classroomId}/batch",
        put(batch::handle_batch_upsert_schedules),
    )
}
