use jiff::Timestamp;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::{find_room_by_id, room_scope};
use crate::modules::exam_schedules::{code_scope_of_schedule, find_schedule_by_id};
use crate::modules::exam_sessions::domain::absence_gap::ABSENCE_LOCK_MS;
use crate::modules::exam_sessions::domain::client_gate::{ClientPlatform, assert_client_verified};
use crate::modules::exam_sessions::domain::{ExamClient, ExamSession, ExamSessionStatus};
use crate::modules::exam_sessions::dtos::{ResumeSessionRequest, ResumeSessionResponseDto};
use crate::modules::exam_sessions::repo;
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
    now: Timestamp,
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

fn precheck_resume(session: &ExamSession, device_id: &str) -> Result<(), ExamError> {
    if session.locked_by_violation {
        return Err(ExamError::forbidden_code(
            "SESSION_LOCKED_BY_VIOLATION",
            "Sesi terkunci karena pelanggaran. Hubungi Teknisi Ruangan",
        ));
    }
    if session.device_id.as_deref().is_some_and(|b| b != device_id) {
        return Err(ExamError::conflict(
            "REBIND",
            "Sesi aktif di perangkat lain. Minta pengawas melepas sesi",
        ));
    }
    Ok(())
}

pub async fn resume_exam_session(
    state: &ExamState,
    user_id: Uuid,
    session_id: Uuid,
    platform: ClientPlatform,
    req: ResumeSessionRequest,
    now: Timestamp,
) -> Result<ResumeSessionResponseDto, ExamError> {
    validate_resume_input(&req)?;
    let found = repo::sessions::find_by_id(&state.pool, session_id)
        .await?
        .filter(|s| s.user_id == user_id)
        .ok_or_else(|| ExamError::not_found_code("SESSION_LOST", "Sesi ujian tidak ditemukan"))?;
    lifecycle_gate::assert_session_open(state, &found, now, None).await?;
    let session = finalize::finalize_if_due(state, found, now).await?;
    if session.status != ExamSessionStatus::InProgress {
        return Err(ExamError::conflict(
            "CONFLICT",
            "Sesi ujian sudah dikumpulkan",
        ));
    }
    let absent_expired = session
        .absent_since
        .is_some_and(|since| now.duration_since(since).as_millis() >= i128::from(ABSENCE_LOCK_MS));
    let (client, code_ok) = if absent_expired {
        (session.client, false)
    } else {
        precheck_resume(&session, &req.device_id)?;
        let cli = verify_resume_client(state, &session, platform, req.seb.as_ref()).await?;
        let ok = code_matches(state, &session, &req.access_code, now).await?;
        (cli, ok)
    };
    let resumed = repo::session_tx::resume_session_tx(
        &state.pool,
        session.id,
        &req.device_id,
        client,
        code_ok,
        now,
    )
    .await?;
    state.my_exams_cache.invalidate(&user_id).await;
    Ok(ResumeSessionResponseDto {
        session_id: resumed.id,
        status: resumed.status,
        deadline: resumed.deadline,
        server_time: now,
        requires_token_reentry: resumed.requires_token_reentry,
    })
}
