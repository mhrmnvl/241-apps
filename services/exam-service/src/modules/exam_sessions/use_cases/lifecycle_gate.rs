use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_activities::{ExamActivity, find_activity_by_id};
use crate::modules::exam_schedules::{
    ExamSchedule, ExamScheduleKind, ExamScheduleStatus, OpenableSchedule, assert_openable,
    find_schedule_by_id, lifecycle_window,
};
use crate::modules::exam_sessions::domain::{ExamSession, ExamSessionStatus};
use crate::modules::exam_sessions::repo;
use crate::state::ExamState;

pub struct ScheduleSource {
    pub activity: Option<ExamActivity>,
    pub event_id: Option<Uuid>,
}

#[derive(Default)]
pub struct WindowClosedPlace {
    pub room_name: Option<String>,
    pub participant_number: Option<String>,
}

pub async fn source_of(
    pool: &PgPool,
    schedule: &ExamSchedule,
) -> Result<ScheduleSource, ExamError> {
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

pub async fn whereabouts(
    state: &ExamState,
    event_id: Option<Uuid>,
    student_id: Uuid,
    semester_id: Uuid,
) -> WindowClosedPlace {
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
    WindowClosedPlace {
        room_name,
        participant_number,
    }
}

fn format_window_closed(base_msg: &str, place: &WindowClosedPlace) -> String {
    let mut msg = base_msg.to_owned();
    if let Some(room) = place.room_name.as_deref() {
        msg.push_str(" di ");
        msg.push_str(room);
    }
    if let Some(num) = place.participant_number.as_deref() {
        msg.push_str(", nomor peserta ");
        msg.push_str(num);
    }
    msg
}

fn is_window_closed(err: &ExamError) -> Option<String> {
    match err {
        ExamError::Platform(platform_core::error::AppError::Conflict {
            code: Some(code),
            message,
        }) if code == "WINDOW_CLOSED" => Some(message.clone()),
        _ => None,
    }
}

pub async fn assert_open(
    state: &ExamState,
    schedule: &ExamSchedule,
    now: DateTime<Utc>,
    runs_until: Option<DateTime<Utc>>,
    student_ctx: Option<(Uuid, Uuid)>,
) -> Result<(), ExamError> {
    if schedule.status != ExamScheduleStatus::Scheduled {
        return Err(ExamError::forbidden_code(
            "SCHEDULE_CANCELLED",
            "Jadwal ujian sudah dibatalkan",
        ));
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
    match assert_openable(&openable, act_status, now) {
        Ok(()) => Ok(()),
        Err(err) => {
            let Some(base_msg) = is_window_closed(&err) else {
                return Err(err);
            };
            let place = match student_ctx {
                Some((student_id, semester_id)) => {
                    whereabouts(state, src.event_id, student_id, semester_id).await
                }
                None => WindowClosedPlace::default(),
            };
            Err(ExamError::conflict(
                "WINDOW_CLOSED",
                format_window_closed(&base_msg, &place),
            ))
        }
    }
}

pub async fn assert_session_open(
    state: &ExamState,
    session: &ExamSession,
    now: DateTime<Utc>,
    student_ctx: Option<(Uuid, Uuid)>,
) -> Result<(), ExamError> {
    let Some(schedule) = find_schedule_by_id(&state.pool, session.schedule_id).await? else {
        return Ok(());
    };
    let runs_until =
        (session.status == ExamSessionStatus::InProgress).then_some(session.finalize_at);
    assert_open(state, &schedule, now, runs_until, student_ctx).await
}
