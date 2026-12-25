use jiff::Timestamp;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::exam_rooms::domain::report_rules::{
    validate_absence_note, validate_field_note,
};
use crate::modules::exam_rooms::domain::reports::{NewExamRoomFieldNote, NewExamRoomReportAbsence};
use crate::modules::exam_rooms::dtos::{
    RecordRoomAbsenceRequest, RecordRoomFieldNoteRequest, RoomReportDto,
};
use crate::modules::exam_rooms::repo;
use crate::modules::exam_schedules::list_schedules_for_event_window;
use crate::state::ExamState;

use super::report_context::{ReportContext, load_editable_context};
use super::report_view::get_room_report;

async fn assert_absence_target(
    state: &ExamState,
    ctx: &ReportContext,
    student_id: Uuid,
    schedule_id: Uuid,
) -> Result<(), AppError> {
    let seats = repo::seats::list_seats_by_room(&state.pool, ctx.room.id).await?;
    let seat = seats
        .iter()
        .find(|s| s.student_id == student_id)
        .ok_or_else(|| AppError::not_found("STUDENT_NOT_IN_ROOM"))?;
    let schedules = list_schedules_for_event_window(
        &state.pool,
        ctx.room.event_id,
        ctx.slot.starts_at,
        ctx.slot.ends_at,
    )
    .await?;
    let schedule = schedules
        .iter()
        .find(|s| s.id == schedule_id)
        .ok_or_else(|| AppError::not_found("SCHEDULE_NOT_AT_THIS_TIME"))?;
    if schedule.classroom_id != seat.classroom_id {
        return Err(AppError::not_found("SCHEDULE_NOT_FOR_STUDENT_CLASSROOM"));
    }
    if repo::monitor_sessions::session_exists_for_schedule_student(
        &state.pool,
        schedule.id,
        seat.student_id,
    )
    .await?
    {
        return Err(AppError::conflict("SESSION_ALREADY_STARTED"));
    }
    Ok(())
}

pub(crate) async fn record_room_absence(
    state: &ExamState,
    user: &AuthenticatedUser,
    room_id: Uuid,
    slot_id: Uuid,
    req: RecordRoomAbsenceRequest,
    now: Timestamp,
) -> Result<RoomReportDto, AppError> {
    if let Some(ref note) = req.note {
        validate_absence_note(note)?;
    }
    let ctx = load_editable_context(&state.pool, user, room_id, slot_id, now).await?;
    assert_absence_target(state, &ctx, req.student_id, req.schedule_id).await?;
    let actor_id = user.user_uuid()?;
    repo::report_absences::record_absence(
        &state.pool,
        &NewExamRoomReportAbsence {
            report_id: ctx.report.id,
            student_id: req.student_id,
            schedule_id: req.schedule_id,
            reason: req.reason,
            note: req.note,
            recorded_by_id: actor_id,
        },
    )
    .await?;
    get_room_report(state, user, room_id, slot_id).await
}

pub(crate) async fn record_room_field_note(
    state: &ExamState,
    user: &AuthenticatedUser,
    room_id: Uuid,
    slot_id: Uuid,
    req: RecordRoomFieldNoteRequest,
    now: Timestamp,
) -> Result<RoomReportDto, AppError> {
    validate_field_note(&req.category, &req.note)?;
    let ctx = load_editable_context(&state.pool, user, room_id, slot_id, now).await?;
    let seats = repo::seats::list_seats_by_room(&state.pool, ctx.room.id).await?;
    if !seats.iter().any(|s| s.student_id == req.student_id) {
        return Err(AppError::not_found("STUDENT_NOT_IN_ROOM"));
    }
    if let Some(session_id) = req.session_id {
        let sess_room =
            repo::monitor_sessions::find_session_room_id(&state.pool, session_id).await?;
        if sess_room != Some(Some(ctx.room.id)) {
            return Err(AppError::not_found("SESSION_NOT_IN_ROOM"));
        }
    }
    let actor_id = user.user_uuid()?;
    repo::report_field_notes::record_field_note(
        &state.pool,
        &NewExamRoomFieldNote {
            report_id: ctx.report.id,
            student_id: req.student_id,
            session_id: req.session_id,
            category: req.category,
            note: req.note,
            recorded_by_id: actor_id,
        },
    )
    .await?;
    get_room_report(state, user, room_id, slot_id).await
}
