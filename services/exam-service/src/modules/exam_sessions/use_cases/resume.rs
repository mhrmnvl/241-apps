use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::{find_room_by_id, room_scope};
use crate::modules::exam_schedules::{code_scope_of_schedule, find_schedule_by_id};
use crate::modules::exam_sessions::domain::absence_gap::ABSENCE_LOCK_MS;
use crate::modules::exam_sessions::domain::client_gate::{ClientPlatform, assert_client_verified};
use crate::modules::exam_sessions::domain::{ExamClient, ExamSession, ExamSessionStatus};
use crate::modules::exam_sessions::dtos::{ResumeSessionRequest, ResumeSessionResponseDto};
use crate::modules::exam_sessions::repo;
use crate::modules::exam_sessions::repo::recovery::{PatchNullable, SessionPatch};
use crate::modules::seb::verify_seb_proof;
use crate::shared::access_code::verify_access_code;
use crate::shared::policy::{ExamType, default_policy};
use crate::state::ExamState;

use super::{finalize, lifecycle_gate};

fn validate_resume_input(req: &ResumeSessionRequest) -> Result<(), ExamError> {
    let code_len = req.access_code.chars().count();
    let dev_len = req.device_id.chars().count();
    if !(4..=12).contains(&code_len) {
        return Err(ExamError::bad_request(
            "Token ujian harus 4 sampai 12 karakter",
        ));
    }
    if req.device_id.trim().is_empty() || dev_len > 100 {
        return Err(ExamError::bad_request("deviceId wajib diisi"));
    }
    Ok(())
}

async fn code_matches(
    state: &ExamState,
    session: &ExamSession,
    given: &str,
    now: DateTime<Utc>,
) -> Result<bool, ExamError> {
    if let Some(room_id) = session.room_id
        && let Some(room) = find_room_by_id(&state.pool, room_id).await?
    {
        return Ok(verify_access_code(
            given,
            &state.access_code_secret,
            &room_scope(room.id),
            room.token_rotation,
            now,
            true,
        ));
    }
    let schedule = find_schedule_by_id(&state.pool, session.schedule_id)
        .await?
        .ok_or_else(|| {
            ExamError::not_found_code("SCHEDULE_GONE", "Jadwal ujian tidak ditemukan")
        })?;
    let scope = code_scope_of_schedule(&schedule, now);
    Ok(verify_access_code(
        given,
        &state.access_code_secret,
        &scope.scope,
        scope.rotation,
        scope.at,
        scope.allow_previous_slot_grace,
    ))
}

async fn check_resume_locks(
    state: &ExamState,
    session: &ExamSession,
    now: DateTime<Utc>,
) -> Result<(), ExamError> {
    if session.locked_by_violation {
        return Err(ExamError::forbidden_code(
            "SESSION_LOCKED_BY_VIOLATION",
            "Sesi terkunci karena pelanggaran. Hubungi Teknisi Ruangan",
        ));
    }
    if let Some(absent_since) = session.absent_since
        && (now - absent_since).num_milliseconds() >= ABSENCE_LOCK_MS
    {
        let patch = SessionPatch {
            locked_by_violation: Some(true),
            ..SessionPatch::default()
        };
        repo::recovery::patch_session(&state.pool, session.id, &patch).await?;
        return Err(ExamError::forbidden_code(
            "SESSION_LOCKED_BY_ABSENCE",
            "Sesi terkunci karena meninggalkan ujian lebih dari 5 menit. Hubungi Teknisi Ruangan",
        ));
    }
    Ok(())
}

async fn verify_resume_client(
    state: &ExamState,
    session: &ExamSession,
    platform: ClientPlatform,
    seb: Option<&crate::modules::seb::SebProof>,
) -> Result<ExamClient, ExamError> {
    let seb_verified = if platform == ClientPlatform::Web {
        verify_seb_proof(state, seb).await?.verified
    } else {
        false
    };
    let allow_web = session
        .policy
        .unwrap_or_else(|| default_policy(ExamType::Midterm))
        .allow_web;
    assert_client_verified(platform, seb_verified, allow_web)?;
    Ok(match platform {
        ClientPlatform::Web => ExamClient::Seb,
        ClientPlatform::Native => ExamClient::Istiqra,
    })
}

async fn apply_resume_patch(
    state: &ExamState,
    session: ExamSession,
    user_id: Uuid,
    client: ExamClient,
    now: DateTime<Utc>,
) -> Result<ResumeSessionResponseDto, ExamError> {
    let patch = SessionPatch {
        requires_token_reentry: Some(false),
        absent_since: PatchNullable::Clear,
        last_seen_at: PatchNullable::Set(now),
        client: Some(client),
        ..SessionPatch::default()
    };
    let resumed = repo::recovery::patch_session(&state.pool, session.id, &patch)
        .await?
        .unwrap_or(session);
    state.my_exams_cache.invalidate(&user_id).await;
    Ok(ResumeSessionResponseDto {
        session_id: resumed.id,
        status: resumed.status,
        deadline: resumed.deadline,
        server_time: now,
        requires_token_reentry: resumed.requires_token_reentry,
    })
}

pub async fn resume_exam_session(
    state: &ExamState,
    user_id: Uuid,
    session_id: Uuid,
    platform: ClientPlatform,
    req: ResumeSessionRequest,
    now: DateTime<Utc>,
) -> Result<ResumeSessionResponseDto, ExamError> {
    validate_resume_input(&req)?;
    let found = repo::sessions::find_by_id(&state.pool, session_id)
        .await?
        .filter(|s| s.user_id == user_id)
        .ok_or_else(|| ExamError::not_found_code("SESSION_LOST", "Sesi ujian tidak ditemukan"))?;
    lifecycle_gate::assert_session_open(state, &found, now, None).await?;
    let session = finalize::finalize_if_due(state, found, now).await?;
    check_resume_locks(state, &session, now).await?;
    if session.status != ExamSessionStatus::InProgress {
        return Err(ExamError::conflict(
            "CONFLICT",
            "Sesi ujian sudah dikumpulkan",
        ));
    }
    if session
        .device_id
        .as_deref()
        .is_some_and(|bound| bound != req.device_id)
    {
        return Err(ExamError::conflict(
            "REBIND",
            "Sesi aktif di perangkat lain. Minta pengawas melepas sesi",
        ));
    }
    let client = verify_resume_client(state, &session, platform, req.seb.as_ref()).await?;
    if !code_matches(state, &session, &req.access_code, now).await? {
        return Err(ExamError::forbidden_code(
            "TOKEN_REENTRY_REQUIRED",
            "Token ujian salah",
        ));
    }
    apply_resume_patch(state, session, user_id, client, now).await
}
