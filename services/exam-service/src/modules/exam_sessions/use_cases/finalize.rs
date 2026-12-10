use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_sessions::domain::{
    ExamAnswerRecord, ExamSession, ExamSessionStatus, SessionAuditAction,
};
use crate::modules::exam_sessions::repo;
use crate::modules::exam_sessions::repo::finalize::{SessionCloseAudit, SessionClosure};
use crate::modules::questions::{ExamAnswerForScoring, PaperSource, compute_session_result};
use crate::state::ExamState;

use super::{audit_session_mirror, load_paper_sources_for_schedule};

pub const FINALIZE_BATCH: i64 = 100;
const MAX_ROUNDS: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinalizeAs {
    Submitted,
    Expired,
}

fn build_closure(
    sources: &[PaperSource],
    answers: &[ExamAnswerRecord],
    as_status: FinalizeAs,
    now: DateTime<Utc>,
) -> SessionClosure {
    let for_scoring: Vec<ExamAnswerForScoring> = answers
        .iter()
        .map(|a| ExamAnswerForScoring {
            id: a.id,
            question_id: a.question_id,
            answer: a.answer.clone(),
            score: a.score,
            graded_at: a.graded_at,
        })
        .collect();
    let result = compute_session_result(sources, &for_scoring);
    let graded = result.pending_manual == 0;
    let fallback = match as_status {
        FinalizeAs::Submitted => ExamSessionStatus::Submitted,
        FinalizeAs::Expired => ExamSessionStatus::Expired,
    };
    SessionClosure {
        status: if graded {
            ExamSessionStatus::Graded
        } else {
            fallback
        },
        submitted_at: (as_status == FinalizeAs::Submitted).then_some(now),
        graded_at: graded.then_some(now),
        raw_score: result.raw_score,
        max_score: result.max_score,
        scores: result.scores,
        publish: !(as_status == FinalizeAs::Expired && answers.is_empty()),
    }
}

async fn close_running(
    state: &ExamState,
    session: &ExamSession,
    as_status: FinalizeAs,
    now: DateTime<Utc>,
    audit: Option<&SessionCloseAudit>,
) -> Result<Option<ExamSession>, ExamError> {
    let (_, sources) = load_paper_sources_for_schedule(&state.pool, session.schedule_id).await?;
    let closed = repo::finalize::close_session_atomic(
        &state.pool,
        session.id,
        |answers| build_closure(&sources, answers, as_status, now),
        audit,
    )
    .await?;
    if let Some(ref updated) = closed {
        state.my_exams_cache.invalidate(&updated.user_id).await;
    }
    Ok(closed)
}

pub async fn finalize_if_due(
    state: &ExamState,
    session: ExamSession,
    now: DateTime<Utc>,
) -> Result<ExamSession, ExamError> {
    if session.status != ExamSessionStatus::InProgress || now < session.finalize_at {
        return Ok(session);
    }
    finalize_session(state, session.id, FinalizeAs::Expired, now).await
}

pub async fn finalize_session(
    state: &ExamState,
    session_id: Uuid,
    as_status: FinalizeAs,
    now: DateTime<Utc>,
) -> Result<ExamSession, ExamError> {
    let session = repo::sessions::find_by_id(&state.pool, session_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Sesi ujian tidak ditemukan"))?;
    if session.status != ExamSessionStatus::InProgress {
        return Ok(session);
    }
    if let Some(closed) = close_running(state, &session, as_status, now, None).await? {
        return Ok(closed);
    }
    repo::sessions::find_by_id(&state.pool, session_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Sesi ujian tidak ditemukan"))
}

pub async fn finalize_if_running(
    state: &ExamState,
    session_id: Uuid,
    as_status: FinalizeAs,
    now: DateTime<Utc>,
    audit: &SessionCloseAudit,
) -> Result<Option<ExamSession>, ExamError> {
    let session = repo::sessions::find_by_id(&state.pool, session_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Sesi ujian tidak ditemukan"))?;
    if session.status != ExamSessionStatus::InProgress {
        return Ok(None);
    }
    close_running(state, &session, as_status, now, Some(audit)).await
}

pub async fn finalize_due_sessions(
    state: &ExamState,
    now: DateTime<Utc>,
) -> Result<usize, ExamError> {
    let mut failed: Vec<Uuid> = Vec::new();
    let mut closed = 0_usize;
    for _ in 0..MAX_ROUNDS {
        let ids = repo::sessions::find_due_ids(&state.pool, now, FINALIZE_BATCH, &failed).await?;
        let batch_len = ids.len();
        for id in ids {
            match finalize_session(state, id, FinalizeAs::Expired, now).await {
                Ok(_) => closed += 1,
                Err(err) => {
                    failed.push(id);
                    tracing::error!(session_id = %id, error = %err, "Failed to finalize session");
                }
            }
        }
        if i64::try_from(batch_len).unwrap_or(0) < FINALIZE_BATCH {
            break;
        }
    }
    Ok(closed)
}

pub async fn close_activity_sessions(
    state: &ExamState,
    activity_id: Uuid,
    actor_id: Uuid,
    now: DateTime<Utc>,
) -> Result<usize, ExamError> {
    let ids = repo::sessions::find_in_progress_ids_by_activity(&state.pool, activity_id).await?;
    let mut closed = 0_usize;
    let audit = SessionCloseAudit {
        action: SessionAuditAction::ClosedByAdmin,
        actor_id,
        reason: "Kegiatan ujian ditutup".to_owned(),
        metadata: json!({ "activityId": activity_id }),
    };
    for id in ids {
        if let Some(session) =
            finalize_if_running(state, id, FinalizeAs::Expired, now, &audit).await?
        {
            closed += 1;
            audit_session_mirror(
                state,
                actor_id,
                "exam.session.closed_by_admin",
                session.id,
                json!({
                    "sessionId": session.id,
                    "activityId": activity_id,
                    "reason": audit.reason
                }),
            )
            .await;
        }
    }
    Ok(closed)
}
