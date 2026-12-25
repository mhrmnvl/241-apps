use jiff::Timestamp;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::exam_schedules::find_schedule_by_id;
use crate::modules::exam_sessions::domain::session_times::{
    earliest_submit_at, effective_min_submit,
};
use crate::modules::exam_sessions::domain::{ExamSession, ExamSessionStatus};
use crate::modules::exam_sessions::dto::{
    SaveAnswersBatchRequest, SubmitSessionRequest, SubmitSessionResponseDto,
};
use crate::modules::exam_sessions::repo;
use crate::state::ExamState;

use super::answers::save_answers_batch;
use super::finalize::{FinalizeAs, finalize_session};
use super::session_access::{SessionActor, load_writable};

fn validate_submit_input(req: &SubmitSessionRequest) -> Result<(), AppError> {
    if let Some(v) = req.violations
        && !(0..=1_000).contains(&v)
    {
        return Err(AppError::bad_request("INVALID_REQUEST").with("field", "violations"));
    }
    if let Some(c) = req.expected_answer_count
        && c < 0
    {
        return Err(AppError::bad_request("INVALID_REQUEST").with("field", "expectedAnswerCount"));
    }
    if let Some(ref pending) = req.pending_answers
        && pending.len() > 250
    {
        return Err(AppError::bad_request("TOO_MANY_ANSWERS").with("max", 250));
    }
    Ok(())
}

async fn closed_submit_response(
    state: &ExamState,
    session: &ExamSession,
    req: &SubmitSessionRequest,
    now: Timestamp,
) -> Result<SubmitSessionResponseDto, AppError> {
    let carried = req.pending_answers.as_deref().unwrap_or(&[]);
    let mut stored = 0_usize;
    for item in carried {
        if let Some(ans) =
            repo::answers::find_answer_by_client_id(&state.pool, session.id, &item.client_id)
                .await?
            && ans.question_id == item.question_id
        {
            stored += 1;
        }
    }
    let count = repo::answers::count_answers(&state.pool, session.id).await?;
    Ok(SubmitSessionResponseDto {
        status: session.status,
        submitted_at: session.submitted_at,
        confirmed_answer_count: count,
        answers_stored: stored == carried.len(),
        server_time: now,
    })
}

async fn flush_pending_and_count(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    pending_answers: Option<Vec<crate::modules::exam_sessions::dto::SaveAnswerItemRequest>>,
    now: Timestamp,
) -> Result<i64, AppError> {
    let Some(pending) = pending_answers.filter(|v| !v.is_empty()) else {
        return repo::answers::count_answers(&state.pool, session_id).await;
    };
    let batch_req = SaveAnswersBatchRequest {
        answers: pending,
        battery_level: None,
        is_charging: None,
        dnd_granted: None,
        lock_task_active: None,
        battery_unrestricted: None,
        pending_local_count: None,
    };
    let batch = save_answers_batch(state, actor, session_id, batch_req, now, true).await?;
    if !batch.skipped.is_empty() {
        return Err(AppError::conflict("REBIND").with("count", batch.skipped.len()));
    }
    Ok(batch.confirmed_count)
}

async fn submit_inner(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    req: SubmitSessionRequest,
    now: Timestamp,
) -> Result<SubmitSessionResponseDto, AppError> {
    validate_submit_input(&req)?;
    let session = load_writable(state, actor, session_id, now).await?;
    if session.status != ExamSessionStatus::InProgress {
        return closed_submit_response(state, &session, &req, now).await;
    }
    let schedule = find_schedule_by_id(&state.pool, session.schedule_id)
        .await?
        .ok_or_else(|| AppError::not_found("SCHEDULE_GONE"))?;
    let min_submit = effective_min_submit(session.policy.as_ref(), schedule.min_submit_minutes);
    if min_submit > 0 && now < earliest_submit_at(session.started_at, min_submit, session.deadline)
    {
        return Err(AppError::conflict("MIN_SUBMIT").with("minutes", min_submit));
    }
    let actual_count =
        flush_pending_and_count(state, actor, session.id, req.pending_answers, now).await?;
    if let Some(expected) = req.expected_answer_count
        && actual_count < expected
    {
        return Err(AppError::conflict("SHORTFALL")
            .with("received", actual_count)
            .with("expected", expected));
    }
    if let Some(violations) = req.violations.filter(|&v| v > 0) {
        repo::sessions::record_violations(&state.pool, session.id, violations).await?;
    }
    let closed = finalize_session(state, session.id, FinalizeAs::Submitted, now).await?;
    Ok(SubmitSessionResponseDto {
        status: closed.status,
        submitted_at: closed.submitted_at,
        confirmed_answer_count: actual_count,
        answers_stored: true,
        server_time: now,
    })
}

pub(crate) async fn submit_exam_session(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    req: SubmitSessionRequest,
    now: Timestamp,
) -> Result<SubmitSessionResponseDto, AppError> {
    let res = submit_inner(state, actor, session_id, req, now).await;
    state.my_exams_cache.invalidate(&actor.user_id).await;
    res
}
