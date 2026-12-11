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
    PatchNullable, RecoveryAuditHeader, RecoveryBuild, RecoveryEffects, SessionPatch,
};
use crate::state::ExamState;

use super::admin_recovery::{authorize_technician, load_session};
use super::audit_session_mirror;

fn build_reopen(
    cur: &ExamSession,
    schedule_ends_at: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> Result<RecoveryBuild, ExamError> {
    let closed = cur.status != ExamSessionStatus::InProgress;
    if !closed && !cur.locked_by_violation {
        return Err(ExamError::conflict(
            "CONFLICT",
            "Sesi masih berjalan dan tidak perlu dibuka",
        ));
    }
    if closed {
        let ends_at = schedule_ends_at
            .ok_or_else(|| ExamError::conflict("CONFLICT", "Jadwal ujian tidak ditemukan"))?;
        let window_end =
            ends_at.max(cur.deadline + TimeDelta::minutes(i64::from(cur.extra_minutes)));
        if now > window_end {
            return Err(ExamError::conflict(
                "CONFLICT",
                "Waktu ujian sudah berakhir. Tambah waktu kompensasi lebih dulu",
            ));
        }
    }
    Ok(RecoveryBuild {
        patch: SessionPatch {
            status: Some(ExamSessionStatus::InProgress),
            submitted_at: PatchNullable::Clear,
            graded_at: PatchNullable::Clear,
            locked_by_violation: Some(false),
            violation_count: Some(0),
            requires_token_reentry: Some(true),
            absent_since: PatchNullable::Clear,
            last_seen_at: PatchNullable::Set(now),
            raw_score: PatchNullable::Clear,
            max_score: PatchNullable::Clear,
            ..SessionPatch::default()
        },
        metadata: json!({ "from": cur.status, "lockedByViolation": cur.locked_by_violation }),
    })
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
    let schedule_ends_at = find_schedule_by_id(&state.pool, session.schedule_id)
        .await?
        .map(|s| s.ends_at);
    let actor_id = user.user_uuid()?;
    let audit = RecoveryAuditHeader {
        action: SessionAuditAction::ReopenSession,
        actor_id,
        reason: trimmed.clone(),
    };
    let effects = RecoveryEffects {
        delete_answers: false,
        clear_answer_scores: true,
        delete_publication: true,
    };
    let (updated, meta) = repo::recovery::recover_one_atomic(
        &state.pool,
        session_id,
        |cur, _| build_reopen(cur, schedule_ends_at, now),
        &audit,
        effects,
    )
    .await?
    .ok_or_else(|| ExamError::conflict("CONFLICT", "Sesi ujian tidak dapat diperbarui"))?;
    state.my_exams_cache.invalidate(&updated.user_id).await;
    let mirror = json!({
        "sessionId": updated.id,
        "reason": trimmed,
        "from": meta["from"],
        "lockedByViolation": meta["lockedByViolation"]
    });
    audit_session_mirror(state, actor_id, "exam.session.reopen", updated.id, mirror).await;
    Ok(updated)
}

fn build_reset(
    cur: &ExamSession,
    answer_count: i64,
    now: DateTime<Utc>,
    deadline: DateTime<Utc>,
    finalize_at: DateTime<Utc>,
) -> RecoveryBuild {
    RecoveryBuild {
        patch: SessionPatch {
            status: Some(ExamSessionStatus::InProgress),
            submitted_at: PatchNullable::Clear,
            graded_at: PatchNullable::Clear,
            locked_by_violation: Some(false),
            violation_count: Some(0),
            requires_token_reentry: Some(true),
            absent_since: PatchNullable::Clear,
            last_seen_at: PatchNullable::Set(now),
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
        },
        metadata: json!({ "from": cur.status, "answerCount": answer_count }),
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
    let actor_id = user.user_uuid()?;
    let audit = RecoveryAuditHeader {
        action: SessionAuditAction::ResetSession,
        actor_id,
        reason: trimmed.clone(),
    };
    let effects = RecoveryEffects {
        delete_answers: true,
        clear_answer_scores: false,
        delete_publication: true,
    };
    let (updated, meta) = repo::recovery::recover_one_atomic(
        &state.pool,
        session_id,
        |cur, answer_count| Ok(build_reset(cur, answer_count, now, deadline, finalize_at)),
        &audit,
        effects,
    )
    .await?
    .ok_or_else(|| ExamError::conflict("CONFLICT", "Sesi ujian tidak dapat diperbarui"))?;
    state.my_exams_cache.invalidate(&updated.user_id).await;
    let mirror = json!({
        "sessionId": updated.id,
        "reason": trimmed,
        "from": meta["from"],
        "answerCount": meta["answerCount"]
    });
    audit_session_mirror(state, actor_id, "exam.session.reset", updated.id, mirror).await;
    Ok(updated)
}
