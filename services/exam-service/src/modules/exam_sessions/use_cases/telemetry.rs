use std::collections::HashSet;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_sessions::domain::absence_gap::violation_limit_of;
use crate::modules::exam_sessions::domain::{
    ExamSessionStatus, NewExamSessionEvent, SessionAuditAction, SessionEventType,
};
use crate::modules::exam_sessions::dtos::{
    RecordSessionEventsRequest, RecordSessionEventsResponseDto, SessionEventDto,
};
use crate::modules::exam_sessions::repo;
use crate::modules::exam_sessions::repo::recovery::{PatchNullable, SessionPatch};
use crate::state::ExamState;

use super::session_access::{SessionActor, load_owned};

const MAX_EVENTS_BATCH: usize = 200;

pub async fn record_violations(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    count: i32,
    now: DateTime<Utc>,
) -> Result<i32, ExamError> {
    if !(0..=1_000).contains(&count) {
        return Err(ExamError::bad_request("count harus 0 sampai 1000"));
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
) -> Result<Vec<NewExamSessionEvent>, ExamError> {
    if req.events.len() > MAX_EVENTS_BATCH {
        return Err(ExamError::bad_request("Maksimal 200 event per permintaan"));
    }
    let mut out = Vec::with_capacity(req.events.len());
    for item in &req.events {
        let cid_len = item.client_id.chars().count();
        if cid_len == 0 || cid_len > 64 {
            return Err(ExamError::bad_request("clientId event tidak valid"));
        }
        if let Some(ref detail) = item.detail
            && detail.chars().count() > 200
        {
            return Err(ExamError::bad_request("detail event maksimal 200 karakter"));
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

async fn last_recovery_at(
    state: &ExamState,
    session_id: Uuid,
) -> Result<Option<DateTime<Utc>>, ExamError> {
    let logs = repo::events::list_audit_logs_by_session(&state.pool, session_id).await?;
    Ok(logs
        .into_iter()
        .filter(|l| {
            matches!(
                l.action,
                SessionAuditAction::ReopenSession | SessionAuditAction::ResetSession
            )
        })
        .map(|l| l.created_at)
        .max())
}

pub async fn record_session_events(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    req: RecordSessionEventsRequest,
    now: DateTime<Utc>,
) -> Result<RecordSessionEventsResponseDto, ExamError> {
    let new_events = validate_events_request(&req)?;
    let session = load_owned(state, actor, session_id, now).await?;
    let known: HashSet<String> = repo::events::list_session_events(&state.pool, session.id)
        .await?
        .into_iter()
        .map(|e| e.client_id)
        .collect();
    let stored = repo::events::record_session_events(&state.pool, session.id, &new_events).await?;
    let recovered_at = last_recovery_at(state, session.id).await?;
    let current: Vec<_> = stored
        .iter()
        .filter(|e| !known.contains(&e.client_id))
        .filter(|e| recovered_at.is_none_or(|rec| e.occurred_at > rec))
        .collect();
    let added = i32::try_from(current.iter().filter(|e| e.is_violation).count()).unwrap_or(0);
    let violation_count = session.violation_count.saturating_add(added);
    let locked = session.locked_by_violation
        || violation_count >= violation_limit_of(session.policy.as_ref());
    let left_app = current
        .iter()
        .find(|e| e.event_type == SessionEventType::LeftApp);
    let patch = SessionPatch {
        requires_token_reentry: Some(session.requires_token_reentry || left_app.is_some()),
        locked_by_violation: Some(locked),
        violation_count: Some(violation_count),
        last_seen_at: PatchNullable::Set(now),
        absent_since: left_app.map_or(PatchNullable::Keep, |e| PatchNullable::Set(e.occurred_at)),
        ..SessionPatch::default()
    };
    let patched = repo::recovery::patch_session(&state.pool, session.id, &patch)
        .await?
        .unwrap_or(session);
    Ok(RecordSessionEventsResponseDto {
        events: stored.into_iter().map(SessionEventDto::from).collect(),
        violation_count: patched.violation_count,
        requires_token_reentry: patched.requires_token_reentry,
        locked_by_violation: patched.locked_by_violation,
        server_time: now,
    })
}
