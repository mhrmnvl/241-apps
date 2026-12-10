use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::{ExamRoomSeat, find_room_by_id, room_scope};
use crate::modules::exam_schedules::{
    ExamSchedule, ExamScheduleKind, ExamScheduleStatus, assess_makeup_eligibility,
    code_scope_of_schedule, find_makeups_of, find_participation, find_schedule_by_id,
};
use crate::modules::exam_sessions::domain::access_attempt::is_locked;
use crate::modules::exam_sessions::domain::client_gate::{ClientPlatform, assert_client_verified};
use crate::modules::exam_sessions::domain::{ExamClient, ExamSession, ExamSessionStatus};
use crate::modules::exam_sessions::dtos::StartedSessionDto;
use crate::modules::exam_sessions::repo;
use crate::modules::exam_sessions::repo::recovery::{PatchNullable, SessionPatch};
use crate::modules::seb::{SebProof, verify_seb_proof};
use crate::shared::access_code::verify_access_code;
use crate::shared::policy::{ExamPolicy, ExamType, default_policy};
use crate::state::ExamState;

use super::{finalize, load_sittings_for_student};

pub async fn assert_schedule_eligibility(
    state: &ExamState,
    schedule: &ExamSchedule,
    student_id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<(), ExamError> {
    if schedule.kind == ExamScheduleKind::Makeup {
        if find_participation(&state.pool, schedule.id, student_id)
            .await?
            .is_none()
        {
            return Err(ExamError::forbidden(
                "Anda tidak terdaftar di ujian susulan ini",
            ));
        }
        if let Some(orig_id) = schedule.makeup_of_id {
            let orig = find_schedule_by_id(&state.pool, orig_id).await?;
            if orig.is_none_or(|o| o.status != ExamScheduleStatus::Scheduled) {
                return Err(ExamError::forbidden("Ujian utama sudah dibatalkan"));
            }
            let sittings =
                load_sittings_for_student(&state.pool, orig_id, student_id, Some(schedule.id))
                    .await?;
            if !assess_makeup_eligibility(&sittings, false).is_eligible() {
                return Err(ExamError::forbidden("Anda sudah mengikuti ujian ini"));
            }
        }
        return Ok(());
    }
    if schedule.classroom_id != classroom_id || schedule.semester_id != semester_id {
        return Err(ExamError::forbidden("Ujian ini bukan untuk kelas Anda"));
    }
    let makeups: Vec<Uuid> = find_makeups_of(&state.pool, schedule.id)
        .await?
        .into_iter()
        .filter(|m| m.status == ExamScheduleStatus::Scheduled)
        .map(|m| m.id)
        .collect();
    if !makeups.is_empty()
        && !repo::sessions::list_by_student_and_schedules(&state.pool, student_id, &makeups)
            .await?
            .is_empty()
    {
        return Err(ExamError::forbidden("Anda sudah mengikuti ujian ini"));
    }
    Ok(())
}

pub async fn verify_start_code(
    state: &ExamState,
    schedule: &ExamSchedule,
    seat: Option<&ExamRoomSeat>,
    student_id: Uuid,
    access_code: &str,
    now: DateTime<Utc>,
) -> Result<(), ExamError> {
    let attempt = repo::access_attempts::get_attempt(&state.pool, schedule.id, student_id).await?;
    if is_locked(attempt, now) {
        return Err(ExamError::too_many_requests(
            "Terlalu banyak percobaan. Coba lagi beberapa menit lagi",
        ));
    }
    let seat_room = match seat {
        Some(s) => find_room_by_id(&state.pool, s.room_id).await?,
        None => None,
    };
    let correct = if let Some(room) = seat_room {
        verify_access_code(
            access_code,
            &state.access_code_secret,
            &room_scope(room.id),
            room.token_rotation,
            now,
            true,
        )
    } else {
        let scope = code_scope_of_schedule(schedule, now);
        verify_access_code(
            access_code,
            &state.access_code_secret,
            &scope.scope,
            scope.rotation,
            scope.at,
            scope.allow_previous_slot_grace,
        )
    };
    if correct {
        if attempt.failures > 0 {
            repo::access_attempts::clear_attempts(&state.pool, schedule.id, student_id).await?;
        }
        return Ok(());
    }
    repo::access_attempts::register_failure(&state.pool, schedule.id, student_id, now).await?;
    Err(ExamError::forbidden("Token ujian salah"))
}

pub async fn verify_platform_client(
    state: &ExamState,
    platform: ClientPlatform,
    seb: Option<&SebProof>,
    policy: &ExamPolicy,
) -> Result<ExamClient, ExamError> {
    let seb_verified = if platform == ClientPlatform::Web {
        verify_seb_proof(state, seb).await?.verified
    } else {
        false
    };
    assert_client_verified(platform, seb_verified, policy.allow_web)?;
    Ok(match platform {
        ClientPlatform::Web => ExamClient::Seb,
        ClientPlatform::Native => ExamClient::Istiqra,
    })
}

pub fn to_started_dto(session: &ExamSession, now: DateTime<Utc>) -> StartedSessionDto {
    StartedSessionDto {
        session_id: session.id,
        deadline: session.deadline.timestamp_millis(),
        server_time: now.timestamp_millis(),
        policy: session
            .policy
            .unwrap_or_else(|| default_policy(ExamType::Midterm)),
    }
}

pub async fn resume_existing(
    state: &ExamState,
    session: ExamSession,
    client: ExamClient,
    device_id: &str,
    now: DateTime<Utc>,
) -> Result<StartedSessionDto, ExamError> {
    let finalized = finalize::finalize_if_due(state, session, now).await?;
    let current = if finalized.client == client {
        finalized
    } else {
        let patch = SessionPatch {
            client: Some(client),
            ..SessionPatch::default()
        };
        repo::recovery::patch_session(&state.pool, finalized.id, &patch)
            .await?
            .unwrap_or(finalized)
    };
    if current.status != ExamSessionStatus::InProgress {
        return Err(ExamError::conflict("CONFLICT", "Ujian sudah dikumpulkan"));
    }
    if current.device_id.as_deref() == Some(device_id) {
        if !current.requires_token_reentry {
            return Ok(to_started_dto(&current, now));
        }
        let patch = SessionPatch {
            requires_token_reentry: Some(false),
            absent_since: PatchNullable::Clear,
            last_seen_at: PatchNullable::Set(now),
            ..SessionPatch::default()
        };
        let cleared = repo::recovery::patch_session(&state.pool, current.id, &patch)
            .await?
            .unwrap_or(current);
        return Ok(to_started_dto(&cleared, now));
    }
    if current.device_id.is_some() {
        return Err(ExamError::conflict(
            "CONFLICT",
            "Sesi aktif di perangkat lain. Minta pengawas melepas sesi",
        ));
    }
    let bound = repo::sessions::bind_device(&state.pool, current.id, device_id)
        .await?
        .ok_or_else(|| {
            ExamError::conflict(
                "CONFLICT",
                "Sesi aktif di perangkat lain. Minta pengawas melepas sesi",
            )
        })?;
    Ok(to_started_dto(&bound, now))
}
