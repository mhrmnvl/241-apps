use jiff::Timestamp;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::clients::assessment::PublishOutcome;
use crate::modules::exam_grading::domain::{
    MAX_PUBLISH_ROUNDS, PUBLISH_BATCH, format_schedule_title,
};
use crate::modules::exam_grading::repo::publications::{find_candidates, mark_failed, mark_sent};
use crate::modules::exam_grading::repo::sessions::find_session_by_id;
use crate::modules::exam_schedules::find_schedule_by_id;
use crate::modules::exam_sessions::{ExamSession, ExamSessionStatus};
use crate::shared::score_scale::scale_score;
use crate::state::ExamState;
use service_clients::assessment::ReceiveExamScoreRequest;

use super::{StudentLabel, student_refs_by_ids};

const TRANSIENT_PREPARE_MSG: &str = "score data could not be completed";

enum PrepareError {
    Permanent(&'static str),
    Transient(String),
}

async fn best_effort_student_label(state: &ExamState, student_id: Uuid) -> Option<StudentLabel> {
    match student_refs_by_ids(state, &[student_id]).await {
        Ok(mut map) => map.remove(&student_id),
        Err(err) => {
            tracing::warn!(student_id = %student_id, error = %err, "student lookup skipped during score publish");
            None
        }
    }
}

async fn resolve_enrollment_id(
    state: &ExamState,
    session: &ExamSession,
    semester_id: Uuid,
) -> Result<Uuid, PrepareError> {
    if let Some(id) = session.enrollment_id {
        return Ok(id);
    }
    state
        .student
        .find_active_enrollment(session.student_id, Some(semester_id))
        .await
        .map_err(|err| PrepareError::Transient(err.to_string()))?
        .map(|e| e.id)
        .ok_or(PrepareError::Permanent(
            "student enrollment not found in this semester",
        ))
}

async fn build_payload(
    state: &ExamState,
    session: &ExamSession,
    now: Timestamp,
) -> Result<ReceiveExamScoreRequest, PrepareError> {
    let schedule = find_schedule_by_id(&state.pool, session.schedule_id)
        .await
        .map_err(|err| PrepareError::Transient(err.to_string()))?
        .ok_or(PrepareError::Permanent("exam schedule not found"))?;
    let enrollment_id = resolve_enrollment_id(state, session, schedule.semester_id).await?;
    let classrooms = state
        .academic
        .classrooms_by_ids(&[schedule.classroom_id])
        .await
        .map_err(|err| PrepareError::Transient(err.to_string()))?;
    let classroom = classrooms
        .into_iter()
        .next()
        .ok_or(PrepareError::Permanent("classroom not found"))?;
    let student = best_effort_student_label(state, session.student_id).await;
    let raw_score = session.raw_score.unwrap_or(0.0);
    let max_score = session.max_score.unwrap_or(0.0);
    Ok(ReceiveExamScoreRequest {
        exam_session_id: session.id,
        enrollment_id,
        student_id: session.student_id,
        student_name: student.as_ref().and_then(|s| s.name.clone()),
        student_nis: student.as_ref().and_then(|s| s.nis.clone()),
        subject_id: schedule.subject_id.unwrap_or_else(Uuid::nil),
        grade_id: classroom.grade_id,
        classroom_id: schedule.classroom_id,
        semester_id: schedule.semester_id,
        exam_title: format_schedule_title(schedule.kind, schedule.package_title.as_deref()),
        event_id: schedule.event_id,
        event_name: schedule.event_name,
        exam_type: Some(schedule.exam_type.as_str().to_owned()),
        raw_score,
        max_score,
        score: scale_score(raw_score, max_score),
        graded_at: session.graded_at.unwrap_or(now),
    })
}

async fn record_failure(
    state: &ExamState,
    session_id: Uuid,
    at: Timestamp,
    reason: &str,
    permanent: bool,
    graded_at: Option<Timestamp>,
) {
    if let Err(err) = mark_failed(&state.pool, session_id, at, reason, permanent, graded_at).await {
        tracing::error!(session_id = %session_id, error = %err, "failed to record score publication failure");
    }
}

async fn handle_prepare_error(
    state: &ExamState,
    session_id: Uuid,
    now: Timestamp,
    graded_at: Option<Timestamp>,
    err: PrepareError,
) {
    match err {
        PrepareError::Permanent(reason) => {
            record_failure(state, session_id, now, reason, true, graded_at).await;
        }
        PrepareError::Transient(detail) => {
            tracing::error!(session_id = %session_id, error = %detail, "score payload preparation failed");
            record_failure(
                state,
                session_id,
                now,
                TRANSIENT_PREPARE_MSG,
                false,
                graded_at,
            )
            .await;
        }
    }
}

async fn apply_outcome(
    state: &ExamState,
    session_id: Uuid,
    now: Timestamp,
    graded_at: Option<Timestamp>,
    outcome: PublishOutcome,
) {
    match outcome {
        PublishOutcome::Sent => {
            if let Err(err) = mark_sent(&state.pool, session_id, now, graded_at).await {
                tracing::error!(session_id = %session_id, error = %err, "failed to mark score publication sent");
            }
        }
        PublishOutcome::Retry(reason) => {
            record_failure(state, session_id, now, &reason, false, graded_at).await;
        }
        PublishOutcome::Rejected(reason) => {
            record_failure(state, session_id, now, &reason, true, graded_at).await;
        }
    }
}

async fn publish_one(state: &ExamState, session_id: Uuid, now: Timestamp) {
    let loaded = find_session_by_id(&state.pool, session_id)
        .await
        .map_err(|err| PrepareError::Transient(err.to_string()))
        .and_then(|opt| opt.ok_or(PrepareError::Permanent("exam session not found")));
    let session = match loaded {
        Ok(s) => s,
        Err(err) => {
            handle_prepare_error(state, session_id, now, None, err).await;
            return;
        }
    };
    if session.status != ExamSessionStatus::Graded {
        return;
    }
    let graded_at = session.graded_at;
    let payload = match build_payload(state, &session, now).await {
        Ok(p) => p,
        Err(err) => {
            handle_prepare_error(state, session_id, now, graded_at, err).await;
            return;
        }
    };
    let outcome = state.score_publisher.publish(&payload).await;
    apply_outcome(state, session_id, now, graded_at, outcome).await;
}

pub async fn publish_pending_scores(state: &ExamState, now: Timestamp) -> Result<usize, AppError> {
    let at = crate::shared::trunc_micros(now);
    let mut seen: Vec<Uuid> = Vec::new();
    let mut attempted = 0_usize;
    let batch_limit = usize::try_from(PUBLISH_BATCH).unwrap_or(50);
    for _ in 0..MAX_PUBLISH_ROUNDS {
        let batch = find_candidates(&state.pool, at, PUBLISH_BATCH, &seen).await?;
        let batch_len = batch.len();
        for candidate in batch {
            seen.push(candidate.session_id);
            attempted += 1;
            publish_one(state, candidate.session_id, at).await;
        }
        if batch_len < batch_limit {
            break;
        }
    }
    Ok(attempted)
}
