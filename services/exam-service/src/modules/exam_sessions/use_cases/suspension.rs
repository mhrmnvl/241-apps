use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_schedules::find_schedule_by_id;
use crate::modules::exam_sessions::domain::session_times::{
    MAX_SUSPENSION_SECONDS, MIN_SUSPENSION_SECONDS, compute_suspension_minutes, shift_deadline_by,
};
use crate::modules::exam_sessions::domain::{
    ExamSessionStatus, NewExamSessionEvent, SessionEventType,
};
use crate::modules::exam_sessions::dtos::{SessionSuspensionDto, SessionSuspensionRequest};
use crate::modules::exam_sessions::repo;
use crate::modules::exam_sessions::repo::recovery::SessionPatch;
use crate::state::ExamState;

use super::session_access::{SessionActor, load_owned};

fn validate_suspension(req: &SessionSuspensionRequest) -> Result<(), ExamError> {
    if !(MIN_SUSPENSION_SECONDS..=MAX_SUSPENSION_SECONDS).contains(&req.seconds) {
        return Err(ExamError::bad_request(
            "Durasi jeda harus 1 sampai 900 detik",
        ));
    }
    if req.client_id.get_version_num() != 4 {
        return Err(ExamError::bad_request("clientId harus UUID v4"));
    }
    Ok(())
}

fn no_extension(
    deadline: DateTime<Utc>,
    finalize_at: DateTime<Utc>,
    suspended_seconds: i32,
) -> SessionSuspensionDto {
    SessionSuspensionDto {
        deadline,
        finalize_at,
        extra_minutes: 0,
        suspended_seconds,
    }
}

async fn apply_suspension_extension(
    state: &ExamState,
    session: crate::modules::exam_sessions::domain::ExamSession,
    seconds: i32,
) -> Result<SessionSuspensionDto, ExamError> {
    let schedule = find_schedule_by_id(&state.pool, session.schedule_id).await?;
    let minutes = compute_suspension_minutes(
        seconds,
        session.extra_minutes,
        session.deadline,
        schedule.map(|s| s.ends_at),
    );
    if minutes == 0 {
        return Ok(no_extension(session.deadline, session.finalize_at, seconds));
    }
    let shifted = shift_deadline_by(session.deadline, session.finalize_at, minutes);
    let patch = SessionPatch {
        extra_minutes: Some(session.extra_minutes + minutes),
        deadline: Some(shifted.deadline),
        finalize_at: Some(shifted.finalize_at),
        ..SessionPatch::default()
    };
    let patched = repo::recovery::patch_session(&state.pool, session.id, &patch)
        .await?
        .unwrap_or(session);
    Ok(SessionSuspensionDto {
        deadline: patched.deadline,
        finalize_at: patched.finalize_at,
        extra_minutes: minutes,
        suspended_seconds: seconds,
    })
}

pub async fn suspend_session(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    req: SessionSuspensionRequest,
    now: DateTime<Utc>,
) -> Result<SessionSuspensionDto, ExamError> {
    validate_suspension(&req)?;
    let session = load_owned(state, actor, session_id, now).await?;
    if session.status != ExamSessionStatus::InProgress {
        return Err(ExamError::conflict(
            "WINDOW_CLOSED",
            "Sesi ujian tidak sedang berjalan",
        ));
    }
    let cid = req.client_id.to_string();
    let existing = repo::events::list_session_events(&state.pool, session.id).await?;
    if existing.iter().any(|e| e.client_id == cid) {
        return Ok(no_extension(
            session.deadline,
            session.finalize_at,
            req.seconds,
        ));
    }
    let event = NewExamSessionEvent {
        client_id: cid,
        event_type: SessionEventType::CallSuspended,
        is_violation: false,
        detail: Some(format!(
            "Ujian dijeda karena panggilan ({} detik)",
            req.seconds
        )),
        occurred_at: now,
    };
    repo::events::record_session_events(&state.pool, session.id, &[event]).await?;
    apply_suspension_extension(state, session, req.seconds).await
}
