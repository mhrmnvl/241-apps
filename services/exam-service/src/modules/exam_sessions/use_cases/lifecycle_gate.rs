use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::exam_activities::{ExamActivity, find_activity_by_id};
use crate::modules::exam_schedules::{
    ExamSchedule, ExamScheduleKind, ExamScheduleStatus, OpenableSchedule, assert_openable,
    find_schedule_by_id, lifecycle_window,
};
use crate::modules::exam_sessions::domain::{ExamSession, ExamSessionStatus};
use crate::modules::exam_sessions::repo;
use crate::state::ExamState;

pub(crate) struct ScheduleSource {
    pub activity: Option<ExamActivity>,
    pub event_id: Option<Uuid>,
}

pub(crate) async fn source_of(
    pool: &PgPool,
    schedule: &ExamSchedule,
) -> Result<ScheduleSource, AppError> {
    let original = if schedule.kind == ExamScheduleKind::Makeup {
        match schedule.makeup_of_id {
            Some(orig_id) => find_schedule_by_id(pool, orig_id).await?,
            None => None,
        }
    } else {
        None
    };
    let owner = original.as_ref().unwrap_or(schedule);
    let activity = match owner.activity_id {
        Some(act_id) => find_activity_by_id(pool, act_id).await?,
        None => None,
    };
    let event_id = activity
        .as_ref()
        .and_then(|a| a.event_id)
        .or(owner.event_id);
    Ok(ScheduleSource { activity, event_id })
}

pub(crate) async fn whereabouts(
    state: &ExamState,
    event_id: Option<Uuid>,
    student_id: Uuid,
    semester_id: Uuid,
) -> (Option<String>, Option<String>) {
    let room_name = match event_id {
        Some(eid) => repo::sessions::find_seat_with_room(&state.pool, eid, student_id)
            .await
            .ok()
            .flatten()
            .map(|seat| seat.room_name),
        None => None,
    };
    let participant_number = state
        .student
        .find_participant_number(student_id, semester_id)
        .await
        .ok()
        .flatten();
    (room_name, participant_number)
}

fn is_window_closed(err: &AppError) -> bool {
    matches!(err, AppError::Conflict(refusal) if refusal.code == "WINDOW_CLOSED")
}

pub(crate) async fn assert_open(
    state: &ExamState,
    schedule: &ExamSchedule,
    now: Timestamp,
    runs_until: Option<Timestamp>,
    student_ctx: Option<(Uuid, Uuid)>,
) -> Result<(), AppError> {
    if schedule.status != ExamScheduleStatus::Scheduled {
        return Err(AppError::forbidden("SCHEDULE_CANCELLED"));
    }
    let src = source_of(&state.pool, schedule).await?;
    let act_win = src.activity.as_ref().map(|a| (a.starts_at, a.ends_at));
    let (starts_at, win_end) = lifecycle_window(
        schedule.kind,
        (schedule.starts_at, schedule.ends_at),
        act_win,
    );
    let ends_at = runs_until.map_or(win_end, |u| u.max(win_end));
    let openable = OpenableSchedule {
        status: schedule.status,
        delivery_mode: schedule.delivery_mode,
        package_id: schedule.package_id,
        kind: schedule.kind,
        starts_at,
        ends_at,
    };
    let act_status = src.activity.as_ref().map(|a| a.status);
    let Err(err) = assert_openable(&openable, act_status, now) else {
        return Ok(());
    };
    let Some((student_id, semester_id)) = student_ctx.filter(|_| is_window_closed(&err)) else {
        return Err(err);
    };
    let (room_name, participant_number) =
        whereabouts(state, src.event_id, student_id, semester_id).await;
    Err(err
        .with("roomName", room_name)
        .with("participantNumber", participant_number))
}

pub(crate) async fn assert_session_open(
    state: &ExamState,
    session: &ExamSession,
    now: Timestamp,
    student_ctx: Option<(Uuid, Uuid)>,
) -> Result<(), AppError> {
    let Some(schedule) = find_schedule_by_id(&state.pool, session.schedule_id).await? else {
        return Ok(());
    };
    let runs_until =
        (session.status == ExamSessionStatus::InProgress).then_some(session.finalize_at);
    assert_open(state, &schedule, now, runs_until, student_ctx).await
}
