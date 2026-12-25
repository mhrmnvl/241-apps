use jiff::Timestamp;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::exam_sessions::domain::{ExamSessionStatus, NewExamSessionEvent};
use crate::modules::exam_sessions::dto::{
    RecordSessionEventsRequest, RecordSessionEventsResponseDto, SessionEventDto,
};
use crate::modules::exam_sessions::repo;
use crate::state::ExamState;

use super::session_access::{SessionActor, load_owned};

const MAX_EVENTS_BATCH: usize = 200;

pub(crate) async fn record_violations(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    count: i32,
    now: Timestamp,
) -> Result<i32, AppError> {
    if !(0..=1_000).contains(&count) {
        return Err(AppError::bad_request("INVALID_REQUEST").with("field", "count"));
    }
    let session = load_owned(state, actor, session_id, now).await?;
    if session.status != ExamSessionStatus::InProgress {
        return Ok(session.violation_count);
    }
    if count > session.violation_count {
        repo::sessions::record_violations(&state.pool, session.id, count).await?;
    }
    Ok(repo::sessions::find_by_id(&state.pool, session.id)
        .await?
        .map_or(count, |s| s.violation_count))
}

fn validate_events_request(
    req: &RecordSessionEventsRequest,
) -> Result<Vec<NewExamSessionEvent>, AppError> {
    if req.events.len() > MAX_EVENTS_BATCH {
        return Err(AppError::bad_request("TOO_MANY_EVENTS").with("max", 200));
    }
    let mut out = Vec::with_capacity(req.events.len());
    for item in &req.events {
        let cid_len = item.client_id.chars().count();
        if cid_len == 0 || cid_len > 64 {
            return Err(AppError::bad_request("INVALID_REQUEST").with("field", "clientId"));
        }
        if let Some(ref detail) = item.detail
            && detail.chars().count() > 200
        {
            return Err(AppError::bad_request("INVALID_REQUEST").with("field", "detail"));
        }
        out.push(NewExamSessionEvent {
            client_id: item.client_id.clone(),
            event_type: item.event_type,
            is_violation: item.is_violation,
            detail: item.detail.clone(),
            occurred_at: item.occurred_at,
        });
    }
    Ok(out)
}

pub(crate) async fn record_session_events(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    req: RecordSessionEventsRequest,
    now: Timestamp,
) -> Result<RecordSessionEventsResponseDto, AppError> {
    let new_events = validate_events_request(&req)?;
    let session = load_owned(state, actor, session_id, now).await?;
    let (stored, patched) =
        repo::telemetry_tx::record_session_events_tx(&state.pool, session.id, &new_events, now)
            .await?
            .unwrap_or((Vec::new(), session));
    Ok(RecordSessionEventsResponseDto {
        events: stored.into_iter().map(SessionEventDto::from).collect(),
        violation_count: patched.violation_count,
        requires_token_reentry: patched.requires_token_reentry,
        locked_by_violation: patched.locked_by_violation,
        server_time: now,
    })
}
