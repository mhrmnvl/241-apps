use chrono::{DateTime, Utc};
use platform_core::auth::AuthenticatedUser;
use serde_json::json;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::{RoomAccessService, assert_recovery_reason};
use crate::modules::exam_schedules::find_schedule_by_id;
use crate::modules::exam_sessions::domain::session_times::{
    assert_extra_minutes, assert_total_extra_minutes, assert_within_past_end, shift_deadline_by,
};
use crate::modules::exam_sessions::domain::{ExamSession, ExamSessionStatus, SessionAuditAction};
use crate::modules::exam_sessions::repo;
use crate::modules::exam_sessions::repo::recovery::{
    PatchNullable, RecoveryAuditHeader, RecoveryBuild, RecoveryEffects, SessionPatch,
};
use crate::state::ExamState;

use super::audit_session_mirror;

pub(crate) async fn load_session(
    state: &ExamState,
    session_id: Uuid,
) -> Result<ExamSession, ExamError> {
    repo::sessions::find_by_id(&state.pool, session_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Sesi ujian tidak ditemukan"))
}

pub(crate) async fn authorize_technician(
    state: &ExamState,
    user: &AuthenticatedUser,
    session: &ExamSession,
) -> Result<(), ExamError> {
    match session.room_id {
        None => RoomAccessService::assert_can_act_without_room(user),
        Some(room_id) => {
            RoomAccessService::new(&state.pool)
                .assert_can_act_as_technician(user, room_id)
                .await?;
            Ok(())
        }
    }
}

async fn authorize_release(
    state: &ExamState,
    user: &AuthenticatedUser,
    session: &ExamSession,
    now: DateTime<Utc>,
) -> Result<(), ExamError> {
    match session.room_id {
        None => RoomAccessService::assert_can_act_without_room(user),
        Some(room_id) => {
            RoomAccessService::new(&state.pool)
                .assert_can_release(user, room_id, now)
                .await?;
            Ok(())
        }
    }
}

fn build_release_patch(
    cur: &ExamSession,
    actor_id: Uuid,
    now: DateTime<Utc>,
) -> Result<RecoveryBuild, ExamError> {
    if cur.status != ExamSessionStatus::InProgress {
        return Err(ExamError::conflict(
            "CONFLICT",
            "Sesi sudah selesai dan tidak bisa dilepas",
        ));
    }
    Ok(RecoveryBuild {
        patch: SessionPatch {
            device_id: PatchNullable::Clear,
            released_at: PatchNullable::Set(now),
            released_by_id: PatchNullable::Set(actor_id),
            requires_token_reentry: Some(true),
            ..SessionPatch::default()
        },
        metadata: json!({ "roomId": cur.room_id }),
    })
}

pub async fn release_session(
    state: &ExamState,
    user: &AuthenticatedUser,
    session_id: Uuid,
    reason: &str,
    now: DateTime<Utc>,
) -> Result<ExamSession, ExamError> {
    let trimmed = assert_recovery_reason(reason)?;
    let session = load_session(state, session_id).await?;
    authorize_release(state, user, &session, now).await?;
    let actor_id = user.user_uuid()?;
    let audit = RecoveryAuditHeader {
        action: SessionAuditAction::ReleaseDevice,
        actor_id,
        reason: trimmed.clone(),
    };
    let (released, _) = repo::recovery::recover_one_atomic(
        &state.pool,
        session_id,
        |cur, _| build_release_patch(cur, actor_id, now),
        &audit,
        RecoveryEffects::default(),
    )
    .await?
    .ok_or_else(|| ExamError::conflict("CONFLICT", "Sesi sudah selesai dan tidak bisa dilepas"))?;
    state.my_exams_cache.invalidate(&released.user_id).await;
    audit_session_mirror(
        state,
        actor_id,
        "exam.session.release",
        released.id,
        json!({ "sessionId": released.id, "reason": trimmed, "roomId": released.room_id }),
    )
    .await;
    Ok(released)
}

fn build_extend_patch(
    cur: &ExamSession,
    added: i32,
    ends_at: DateTime<Utc>,
) -> Result<RecoveryBuild, ExamError> {
    if cur.status != ExamSessionStatus::InProgress {
        return Err(ExamError::conflict(
            "CONFLICT",
            "Hanya sesi yang sedang berjalan yang bisa ditambah waktunya",
        ));
    }
    let next_extra = cur.extra_minutes + added;
    assert_total_extra_minutes(next_extra)?;
    let shifted = shift_deadline_by(cur.deadline, cur.finalize_at, added);
    assert_within_past_end(shifted.deadline, ends_at)?;
    Ok(RecoveryBuild {
        patch: SessionPatch {
            extra_minutes: Some(next_extra),
            deadline: Some(shifted.deadline),
            finalize_at: Some(shifted.finalize_at),
            ..SessionPatch::default()
        },
        metadata: json!({ "minutes": added, "extraMinutes": next_extra }),
    })
}

pub async fn extend_session_time(
    state: &ExamState,
    user: &AuthenticatedUser,
    session_id: Uuid,
    minutes: i32,
    reason: &str,
) -> Result<ExamSession, ExamError> {
    let added = assert_extra_minutes(minutes)?;
    let trimmed = assert_recovery_reason(reason)?;
    let session = load_session(state, session_id).await?;
    authorize_technician(state, user, &session).await?;
    let schedule = find_schedule_by_id(&state.pool, session.schedule_id)
        .await?
        .ok_or_else(|| ExamError::conflict("CONFLICT", "Jadwal ujian tidak ditemukan"))?;
    let ends_at = schedule.ends_at;
    let actor_id = user.user_uuid()?;
    let audit = RecoveryAuditHeader {
        action: SessionAuditAction::ExtendTime,
        actor_id,
        reason: trimmed.clone(),
    };
    let (updated, _) = repo::recovery::recover_one_atomic(
        &state.pool,
        session_id,
        |cur, _| build_extend_patch(cur, added, ends_at),
        &audit,
        RecoveryEffects::default(),
    )
    .await?
    .ok_or_else(|| ExamError::conflict("CONFLICT", "Sesi ujian tidak dapat diperbarui"))?;
    state.my_exams_cache.invalidate(&updated.user_id).await;
    audit_session_mirror(
        state,
        actor_id,
        "exam.session.extend_time",
        updated.id,
        json!({
            "sessionId": updated.id,
            "reason": trimmed,
            "minutes": added,
            "extraMinutes": updated.extra_minutes
        }),
    )
    .await;
    Ok(updated)
}
