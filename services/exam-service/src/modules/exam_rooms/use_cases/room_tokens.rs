use jiff::Timestamp;
use platform_core::auth::AuthenticatedUser;
use serde_json::json;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::domain::{
    NewExamSessionAuditLog, SessionAuditAction, assert_recovery_reason, room_scope,
};
use crate::modules::exam_rooms::dtos::RoomAccessCodeDto;
use crate::modules::exam_rooms::repo;
use crate::shared::access_code::derive_access_code;
use crate::state::ExamState;

use super::{RoomAccessService, audit_mirror};

pub(crate) async fn get_room_access_code(
    state: &ExamState,
    user: &AuthenticatedUser,
    room_id: Uuid,
) -> Result<RoomAccessCodeDto, ExamError> {
    let room = RoomAccessService::new(&state.pool)
        .assert_can_view(user, room_id)
        .await?;
    let derived = derive_access_code(
        &state.access_code_secret,
        &room_scope(room.id),
        room.token_rotation,
        Timestamp::now(),
    );
    Ok(RoomAccessCodeDto {
        access_code: derived.code,
        rotation: room.token_rotation,
        expires_at: derived.expires_at,
    })
}

pub(crate) async fn rotate_room_token(
    state: &ExamState,
    user: &AuthenticatedUser,
    room_id: Uuid,
    reason: &str,
) -> Result<RoomAccessCodeDto, ExamError> {
    RoomAccessService::new(&state.pool)
        .assert_can_act_as_technician(user, room_id)
        .await?;
    let trimmed = assert_recovery_reason(reason)?;
    let actor_id = user.user_uuid()?;
    let audit = NewExamSessionAuditLog {
        session_id: None,
        room_id: Some(room_id),
        schedule_id: None,
        action: SessionAuditAction::RotateRoomToken,
        actor_id,
        reason: trimmed.clone(),
        metadata: json!({}),
    };
    let room = repo::rooms::rotate_room_token(&state.pool, room_id, &audit)
        .await?
        .ok_or_else(|| ExamError::not_found("Ruangan ujian tidak ditemukan"))?;
    audit_mirror(
        state,
        actor_id,
        "exam.room.rotate_token",
        "exam_room",
        room_id,
        json!({ "roomId": room_id, "reason": trimmed }),
    )
    .await;
    let derived = derive_access_code(
        &state.access_code_secret,
        &room_scope(room.id),
        room.token_rotation,
        Timestamp::now(),
    );
    Ok(RoomAccessCodeDto {
        access_code: derived.code,
        rotation: room.token_rotation,
        expires_at: derived.expires_at,
    })
}
