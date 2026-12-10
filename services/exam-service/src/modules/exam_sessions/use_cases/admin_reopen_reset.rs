use chrono::{DateTime, TimeDelta, Utc};
use platform_core::auth::AuthenticatedUser;
use serde_json::json;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::assert_recovery_reason;
use crate::modules::exam_schedules::find_schedule_by_id;
use crate::modules::exam_sessions::domain::session_times::compute_times;
use crate::modules::exam_sessions::domain::{ExamSession, ExamSessionStatus, SessionAuditAction};
use crate::modules::exam_sessions::repo;
use crate::modules::exam_sessions::repo::recovery::{
    PatchNullable, RecoveryAuditEntry, RecoveryEffects, SessionPatch,
};
use crate::state::ExamState;

use super::admin_recovery::{authorize_technician, load_session};
use super::audit_session_mirror;

fn reopen_patch() -> SessionPatch {
    SessionPatch {
        status: Some(ExamSessionStatus::InProgress),
        submitted_at: PatchNullable::Clear,
        graded_at: PatchNullable::Clear,
        locked_by_violation: Some(false),
        violation_count: Some(0),
        requires_token_reentry: Some(true),
        raw_score: PatchNullable::Clear,
        max_score: PatchNullable::Clear,
        ..SessionPatch::default()
    }
}

async fn assert_reopen_window(
    state: &ExamState,
    session: &ExamSession,
    now: DateTime<Utc>,
) -> Result<(), ExamError> {
    let schedule = find_schedule_by_id(&state.pool, session.schedule_id)
        .await?
        .ok_or_else(|| ExamError::conflict("CONFLICT", "Jadwal ujian tidak ditemukan"))?;
    let window_end = schedule
        .ends_at
        .max(session.deadline + TimeDelta::minutes(i64::from(session.extra_minutes)));
    if now > window_end {
        return Err(ExamError::conflict(
            "CONFLICT",
            "Waktu ujian sudah berakhir. Tambah waktu kompensasi lebih dulu",
        ));
    }
    Ok(())
}

async fn validate_reopen_state(
    state: &ExamState,
    session: &ExamSession,
    now: DateTime<Utc>,
) -> Result<(), ExamError> {
    let closed = session.status != ExamSessionStatus::InProgress;
    if !closed && !session.locked_by_violation {
        return Err(ExamError::conflict(
            "CONFLICT",
            "Sesi masih berjalan dan tidak perlu dibuka",
        ));
    }
    if closed {
        assert_reopen_window(state, session, now).await?;
    }
    Ok(())
}

pub async fn reopen_session(
    state: &ExamState,
    user: &AuthenticatedUser,
    session_id: Uuid,
    reason: &str,
    now: DateTime<Utc>,
) -> Result<ExamSession, ExamError> {
    let trimmed = assert_recovery_reason(reason)?;
    let session = load_session(state, session_id).await?;
    authorize_technician(state, user, &session).await?;
    validate_reopen_state(state, &session, now).await?;
    let actor_id = user.user_uuid()?;
    let meta = json!({ "from": session.status, "lockedByViolation": session.locked_by_violation });
    let audit = RecoveryAuditEntry {
        action: SessionAuditAction::ReopenSession,
        actor_id,
        reason: trimmed.clone(),
        metadata: meta,
    };
    let effects = RecoveryEffects {
        delete_answers: false,
        clear_answer_scores: true,
        delete_publication: true,
    };
    let updated = repo::recovery::recover_one_atomic(
        &state.pool,
        session_id,
        |_| Ok(reopen_patch()),
        &audit,
        effects,
    )
    .await?
    .ok_or_else(|| ExamError::conflict("CONFLICT", "Sesi ujian tidak dapat diperbarui"))?;
    state.my_exams_cache.invalidate(&updated.user_id).await;
    let mirror = json!({
        "sessionId": updated.id,
        "reason": trimmed,
        "from": session.status,
        "lockedByViolation": session.locked_by_violation
    });
    audit_session_mirror(state, actor_id, "exam.session.reopen", updated.id, mirror).await;
    Ok(updated)
}

fn reset_patch(
    now: DateTime<Utc>,
    deadline: DateTime<Utc>,
    finalize_at: DateTime<Utc>,
) -> SessionPatch {
    SessionPatch {
        status: Some(ExamSessionStatus::InProgress),
        submitted_at: PatchNullable::Clear,
        graded_at: PatchNullable::Clear,
        locked_by_violation: Some(false),
        violation_count: Some(0),
        requires_token_reentry: Some(true),
        extra_minutes: Some(0),
        shuffle_seed: Some(Uuid::new_v4().simple().to_string()),
        started_at: Some(now),
        deadline: Some(deadline),
        finalize_at: Some(finalize_at),
        raw_score: PatchNullable::Clear,
        max_score: PatchNullable::Clear,
        synced_answer_count: Some(0),
        unsynced_count: Some(0),
        ..SessionPatch::default()
    }
}

async fn compute_reset_times(
    state: &ExamState,
    schedule_id: Uuid,
    now: DateTime<Utc>,
) -> Result<(DateTime<Utc>, DateTime<Utc>), ExamError> {
    let schedule = find_schedule_by_id(&state.pool, schedule_id)
        .await?
        .ok_or_else(|| ExamError::conflict("CONFLICT", "Jadwal ujian tidak ditemukan"))?;
    if now >= schedule.ends_at {
        return Err(ExamError::conflict(
            "CONFLICT",
            "Waktu ujian sudah berakhir",
        ));
    }
    let times = compute_times(now, schedule.duration_minutes, schedule.ends_at);
    Ok((times.deadline, times.finalize_at))
}

pub async fn reset_session(
    state: &ExamState,
    user: &AuthenticatedUser,
    session_id: Uuid,
    reason: &str,
    now: DateTime<Utc>,
) -> Result<ExamSession, ExamError> {
    let trimmed = assert_recovery_reason(reason)?;
    let session = load_session(state, session_id).await?;
    authorize_technician(state, user, &session).await?;
    let (deadline, finalize_at) = compute_reset_times(state, session.schedule_id, now).await?;
    let answer_count = repo::answers::count_answers(&state.pool, session.id).await?;
    let actor_id = user.user_uuid()?;
    let audit = RecoveryAuditEntry {
        action: SessionAuditAction::ResetSession,
        actor_id,
        reason: trimmed.clone(),
        metadata: json!({ "from": session.status, "answerCount": answer_count }),
    };
    let effects = RecoveryEffects {
        delete_answers: true,
        clear_answer_scores: false,
        delete_publication: true,
    };
    let updated = repo::recovery::recover_one_atomic(
        &state.pool,
        session_id,
        |_| Ok(reset_patch(now, deadline, finalize_at)),
        &audit,
        effects,
    )
    .await?
    .ok_or_else(|| ExamError::conflict("CONFLICT", "Sesi ujian tidak dapat diperbarui"))?;
    state.my_exams_cache.invalidate(&updated.user_id).await;
    let mirror = json!({
        "sessionId": updated.id,
        "reason": trimmed,
        "from": session.status,
        "answerCount": answer_count
    });
    audit_session_mirror(state, actor_id, "exam.session.reset", updated.id, mirror).await;
    Ok(updated)
}
