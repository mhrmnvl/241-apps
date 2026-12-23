use platform_core::error::AppError;
use platform_core::auth::AuthenticatedUser;
use serde_json::json;
use uuid::Uuid;

use crate::modules::exam_rooms::domain::{
    RecoverySession, assert_extra_minutes, assert_recovery_reason,
};
use crate::modules::exam_rooms::dtos::{ExtendRoomTimeRequest, SeatFlagDto};
use crate::modules::exam_rooms::repo;
use crate::state::ExamState;

use super::{RoomAccessService, audit_mirror};

pub(crate) async fn allow_late_entry(
    state: &ExamState,
    user: &AuthenticatedUser,
    room_id: Uuid,
    student_id: Uuid,
    reason: &str,
) -> Result<SeatFlagDto, AppError> {
    let trimmed = assert_recovery_reason(reason)?;
    let room = RoomAccessService::new(&state.pool)
        .assert_can_act_as_technician(user, room_id)
        .await?;
    let actor_id = user.user_uuid()?;
    let outcome = repo::allow_late::allow_late_entry_atomic(
        &state.pool,
        room.event_id,
        room.id,
        student_id,
        actor_id,
        &trimmed,
    )
    .await?;
    if let Some(uid) = outcome.invalidated_user_id {
        state.my_exams_cache.invalidate(&uid).await;
    }
    audit_mirror(
        state,
        actor_id,
        "exam.room.allow_late_entry",
        "exam_room",
        room.id,
        json!({ "roomId": room.id, "studentId": student_id, "reason": trimmed }),
    )
    .await;
    Ok(SeatFlagDto {
        student_id: outcome.student_id,
        allow_late_entry: outcome.allow_late_entry,
    })
}

pub(crate) async fn extend_room_time(
    state: &ExamState,
    user: &AuthenticatedUser,
    room_id: Uuid,
    req: ExtendRoomTimeRequest,
) -> Result<Vec<RecoverySession>, AppError> {
    let added = assert_extra_minutes(req.minutes)?;
    let trimmed = assert_recovery_reason(&req.reason)?;
    RoomAccessService::new(&state.pool)
        .assert_can_act_as_technician(user, room_id)
        .await?;
    let actor_id = user.user_uuid()?;
    let updated =
        repo::extend_time::extend_room_time_atomic(&state.pool, room_id, added, actor_id, &trimmed)
            .await?;
    for session in &updated {
        state.my_exams_cache.invalidate(&session.user_id).await;
    }
    audit_mirror(
        state,
        actor_id,
        "exam.room.extend_time",
        "exam_room",
        room_id,
        json!({
            "roomId": room_id,
            "reason": trimmed,
            "minutes": added,
            "sessionCount": updated.len(),
        }),
    )
    .await;
    Ok(updated)
}
