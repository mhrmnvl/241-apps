use jiff::Timestamp;
use platform_core::auth::AuthenticatedUser;
use serde_json::json;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::domain::{ExamRoomSupervisor, assert_recovery_reason};
use crate::modules::exam_rooms::dtos::{
    AssignSupervisorRequest, GenerateRoomSlotsResponseDto, SubstituteSupervisorRequest,
};
use crate::modules::exam_rooms::repo;
use crate::shared::teacher_scope::has_permission;
use crate::state::ExamState;

use super::{PERM_MANAGE_ALL, RoomAccessService, audit_mirror};

const MAX_SUBSTITUTE_REASON_LENGTH: usize = 200;

pub(crate) async fn generate_supervisor_slots(
    state: &ExamState,
    event_id: Uuid,
) -> Result<GenerateRoomSlotsResponseDto, ExamError> {
    let (created, skipped) =
        repo::supervisor_slots::generate_room_slots_atomic(&state.pool, event_id).await?;
    Ok(GenerateRoomSlotsResponseDto { created, skipped })
}

pub(crate) async fn list_supervisors(
    state: &ExamState,
    user: &AuthenticatedUser,
    room_id: Uuid,
) -> Result<Vec<ExamRoomSupervisor>, ExamError> {
    RoomAccessService::new(&state.pool)
        .assert_can_view(user, room_id)
        .await?;
    repo::supervisors::list_supervisors(&state.pool, room_id).await
}

pub(crate) async fn assign_supervisor(
    state: &ExamState,
    user: &AuthenticatedUser,
    room_id: Uuid,
    req: AssignSupervisorRequest,
) -> Result<ExamRoomSupervisor, ExamError> {
    let reason = assert_recovery_reason(&req.reason)?;
    if req.starts_at >= req.ends_at {
        return Err(ExamError::conflict(
            "INVALID_SUPERVISOR_WINDOW",
            "Waktu mulai pengawas harus sebelum waktu selesai",
        ));
    }
    let actor_id = user.user_uuid()?;
    let slot = repo::supervisors::assign_supervisor_with_audit(
        &state.pool,
        room_id,
        req.scheduled_user_id,
        req.starts_at,
        req.ends_at,
        actor_id,
        &reason,
    )
    .await?;
    audit_mirror(
        state,
        actor_id,
        "exam.room.assign_supervisor",
        "exam_room",
        room_id,
        json!({ "roomId": room_id, "slotId": slot.id, "reason": reason }),
    )
    .await;
    Ok(slot)
}

pub(crate) async fn substitute_supervisor(
    state: &ExamState,
    user: &AuthenticatedUser,
    room_id: Uuid,
    slot_id: Uuid,
    req: SubstituteSupervisorRequest,
) -> Result<ExamRoomSupervisor, ExamError> {
    let reason = assert_recovery_reason(&req.reason)?;
    if reason.chars().count() > MAX_SUBSTITUTE_REASON_LENGTH {
        return Err(ExamError::bad_request(format!(
            "Alasan penggantian maksimal {MAX_SUBSTITUTE_REASON_LENGTH} karakter"
        )));
    }
    if !has_permission(user, PERM_MANAGE_ALL) {
        RoomAccessService::new(&state.pool)
            .assert_can_act_as_technician(user, room_id)
            .await?;
    }
    let actor_id = user.user_uuid()?;
    let substituted = repo::supervisors::substitute_supervisor(
        &state.pool,
        room_id,
        slot_id,
        req.actual_user_id,
        actor_id,
        &reason,
        Timestamp::now(),
    )
    .await?
    .ok_or_else(|| ExamError::not_found("Jadwal pengawas tidak ditemukan"))?;
    audit_mirror(
        state,
        actor_id,
        "exam.room.substitute_supervisor",
        "exam_room",
        room_id,
        json!({ "roomId": room_id, "slotId": slot_id, "reason": reason }),
    )
    .await;
    Ok(substituted)
}
