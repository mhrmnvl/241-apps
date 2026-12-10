use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_sessions::domain::absence_gap::{
    evaluate_absence_gap, violation_limit_of,
};
use crate::modules::exam_sessions::domain::{
    ExamSession, ExamSessionStatus, NewExamSessionEvent, SessionEventType,
};
use crate::modules::exam_sessions::dtos::SessionHeartbeatDto;
use crate::modules::exam_sessions::repo;
use crate::modules::exam_sessions::repo::recovery::{PatchNullable, SessionPatch};
use crate::shared::policy::{ExamType, default_policy};
use crate::state::ExamState;

use super::session_access::{SessionActor, load_owned};

async fn check_absence_gap(
    state: &ExamState,
    session: &ExamSession,
    now: DateTime<Utc>,
) -> Result<(), ExamError> {
    if session.status != ExamSessionStatus::InProgress {
        return Ok(());
    }
    let policy = session
        .policy
        .unwrap_or_else(|| default_policy(ExamType::Midterm));
    let events = repo::events::list_session_events(&state.pool, session.id).await?;
    let prior_gaps = events
        .iter()
        .filter(|e| e.event_type == SessionEventType::AbsenceGap)
        .count();
    let eval = evaluate_absence_gap(session.last_seen_at, now, &policy, prior_gaps);
    if !eval.record {
        return Ok(());
    }
    let gap_event = NewExamSessionEvent {
        client_id: Uuid::new_v4().to_string(),
        event_type: SessionEventType::AbsenceGap,
        is_violation: eval.counts_as_violation,
        detail: Some(format!("Hilang {} detik", eval.seconds)),
        occurred_at: now,
    };
    repo::events::record_session_events(&state.pool, session.id, &[gap_event]).await?;
    let violation_count = session
        .violation_count
        .saturating_add(i32::from(eval.counts_as_violation));
    let patch = SessionPatch {
        requires_token_reentry: Some(session.requires_token_reentry || eval.require_token),
        locked_by_violation: Some(
            session.locked_by_violation
                || violation_count >= violation_limit_of(session.policy.as_ref()),
        ),
        violation_count: Some(violation_count),
        absent_since: if eval.require_token {
            PatchNullable::Set(now)
        } else {
            PatchNullable::Keep
        },
        ..SessionPatch::default()
    };
    repo::recovery::patch_session(&state.pool, session.id, &patch).await?;
    Ok(())
}

pub async fn session_heartbeat(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    now: DateTime<Utc>,
) -> Result<SessionHeartbeatDto, ExamError> {
    let session = load_owned(state, actor, session_id, now).await?;
    if session.status != ExamSessionStatus::InProgress {
        return Ok(SessionHeartbeatDto {
            locked_by_violation: session.locked_by_violation,
            requires_token_reentry: session.requires_token_reentry,
            absent_since: session.absent_since,
            deadline: session.deadline,
            server_time: now,
        });
    }
    check_absence_gap(state, &session, now).await?;
    let patch = SessionPatch {
        last_seen_at: PatchNullable::Set(now),
        ..SessionPatch::default()
    };
    let patched = repo::recovery::patch_session(&state.pool, session.id, &patch)
        .await?
        .unwrap_or(session);
    Ok(SessionHeartbeatDto {
        locked_by_violation: patched.locked_by_violation,
        requires_token_reentry: patched.requires_token_reentry,
        absent_since: patched.absent_since,
        deadline: patched.deadline,
        server_time: now,
    })
}
