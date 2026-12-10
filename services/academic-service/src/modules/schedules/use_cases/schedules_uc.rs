use platform_core::error::AppError;
use uuid::Uuid;

use super::resolve_teacher_conflict_error;
use super::schedule_reads_uc::enrich_one;
use crate::modules::schedules::domain::schedule_dtos::{ScheduleDto, classroom_conflict_error};
use crate::modules::schedules::domain::schedule_inputs::{
    CreateScheduleInput, UpdateScheduleInput,
};
use crate::modules::schedules::repo::{
    TeachingAssignmentBrief, schedule_commands, schedule_conflicts, schedule_queries,
};
use crate::shared::day::Day;
use crate::state::AcademicState;

const NOT_FOUND_ERR: &str = "Jadwal tidak ditemukan";
const DUP_ERR: &str = "Jadwal sudah ada untuk penugasan, hari, dan jam pelajaran tersebut";

async fn assert_slot_free(
    state: &AcademicState,
    ta: &TeachingAssignmentBrief,
    time_slot_id: Uuid,
    day: Day,
    exclude_id: Option<Uuid>,
) -> Result<(), AppError> {
    if let Some(clash) = schedule_conflicts::find_classroom_conflict(
        &state.pool,
        ta.classroom_id,
        ta.semester_id,
        time_slot_id,
        day,
        exclude_id,
    )
    .await?
    {
        return Err(classroom_conflict_error(&clash));
    }
    if let Some(clash) = schedule_conflicts::find_teacher_conflict(
        &state.pool,
        ta.employee_id,
        ta.semester_id,
        time_slot_id,
        day,
        exclude_id,
    )
    .await?
    {
        return Err(resolve_teacher_conflict_error(state, &clash).await);
    }
    Ok(())
}

async fn validate_slot_assignment(
    state: &AcademicState,
    ta_id: Uuid,
    slot_id: Uuid,
    day: Day,
    exclude_id: Option<Uuid>,
) -> Result<(), AppError> {
    let ta = schedule_conflicts::find_live_teaching_assignment(&state.pool, ta_id)
        .await?
        .ok_or_else(|| AppError::bad_request("Penugasan mengajar tidak ditemukan"))?;
    if !schedule_conflicts::live_time_slot_exists(&state.pool, slot_id).await? {
        return Err(AppError::bad_request("Jam pelajaran tidak ditemukan"));
    }
    if schedule_conflicts::has_duplicate(&state.pool, ta_id, day, slot_id, exclude_id).await? {
        return Err(AppError::conflict("DUPLICATE_RECORD", DUP_ERR));
    }
    assert_slot_free(state, &ta, slot_id, day, exclude_id).await
}

pub(crate) async fn create(
    state: &AcademicState,
    input: CreateScheduleInput,
) -> Result<ScheduleDto, AppError> {
    let validated = input.validate()?;
    validate_slot_assignment(
        state,
        validated.teaching_assignment_id,
        validated.time_slot_id,
        validated.day,
        None,
    )
    .await?;
    let row = schedule_commands::restore_or_insert(&state.pool, &validated).await?;
    enrich_one(state, row).await
}

pub(crate) async fn update(
    state: &AcademicState,
    id: Uuid,
    input: UpdateScheduleInput,
) -> Result<ScheduleDto, AppError> {
    let validated = input.validate()?;
    let current = schedule_queries::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found(NOT_FOUND_ERR))?;
    let current_day = Day::from_db(&current.day)?;
    let ta_id = validated
        .teaching_assignment_id
        .unwrap_or(current.teaching_assignment_id);
    let slot_id = validated.time_slot_id.unwrap_or(current.time_slot_id);
    let day = validated.day.unwrap_or(current_day);
    let tuple_changed = (ta_id, slot_id, day)
        != (
            current.teaching_assignment_id,
            current.time_slot_id,
            current_day,
        );
    if tuple_changed {
        validate_slot_assignment(state, ta_id, slot_id, day, Some(id)).await?;
    }
    let row = schedule_commands::update(&state.pool, id, &validated).await?;
    enrich_one(state, row).await
}

pub(crate) async fn delete(state: &AcademicState, id: Uuid) -> Result<(), AppError> {
    schedule_commands::soft_delete(&state.pool, id).await
}
