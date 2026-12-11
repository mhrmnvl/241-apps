use std::collections::{HashMap, HashSet};

use platform_core::auth::AuthenticatedUser;
use serde_json::json;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::domain::{
    ExamRoomSeat, NewExamSessionAuditLog, SessionAuditAction,
};
use crate::modules::exam_rooms::dtos::{
    ResetCredentialsDto, ResetCredentialsItemDto, ResetCredentialsRequest,
};
use crate::modules::exam_rooms::repo;
use crate::state::ExamState;

use super::audit_mirror;

fn dedup_preserve_order(ids: impl IntoIterator<Item = Uuid>) -> Vec<Uuid> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for id in ids {
        if seen.insert(id) {
            out.push(id);
        }
    }
    out
}

async fn load_target_seats(
    state: &ExamState,
    event_id: Uuid,
    room_id: Option<Uuid>,
) -> Result<Vec<ExamRoomSeat>, ExamError> {
    if repo::events::find_event_by_id(&state.pool, event_id)
        .await?
        .is_none()
    {
        return Err(ExamError::not_found("Acara ujian tidak ditemukan"));
    }
    let mut rooms = repo::rooms::list_rooms_by_event(&state.pool, event_id).await?;
    if let Some(target) = room_id {
        rooms.retain(|r| r.id == target);
        if rooms.is_empty() {
            return Err(ExamError::not_found("Ruang tidak ditemukan"));
        }
    }
    let room_set: HashSet<Uuid> = rooms.into_iter().map(|r| r.id).collect();
    Ok(repo::seats::list_seats_by_event(&state.pool, event_id)
        .await?
        .into_iter()
        .filter(|s| room_set.contains(&s.room_id))
        .collect())
}

async fn record_reset_audit(
    state: &ExamState,
    actor_id: Uuid,
    event_id: Uuid,
    room_id: Option<Uuid>,
    count: usize,
) -> Result<(), ExamError> {
    repo::audit::write_audit_log(
        &state.pool,
        &NewExamSessionAuditLog {
            session_id: None,
            room_id,
            schedule_id: None,
            action: SessionAuditAction::ResetCredentials,
            actor_id,
            reason: "Reset kata sandi peserta ujian".to_owned(),
            metadata: json!({ "count": count }),
        },
    )
    .await?;
    audit_mirror(
        state,
        actor_id,
        "exam.credentials.reset",
        "exam_event",
        event_id,
        json!({ "eventId": event_id, "roomId": room_id, "count": count }),
    )
    .await;
    Ok(())
}

pub(crate) async fn reset_event_credentials(
    state: &ExamState,
    user: &AuthenticatedUser,
    event_id: Uuid,
    room_id: Option<Uuid>,
    req: ResetCredentialsRequest,
) -> Result<ResetCredentialsDto, ExamError> {
    if !req.confirm {
        return Err(ExamError::bad_request(
            "Konfirmasi reset kata sandi wajib bernilai true",
        ));
    }
    let seats = load_target_seats(state, event_id, room_id).await?;
    if seats.is_empty() {
        return Ok(ResetCredentialsDto {
            items: Vec::new(),
            skipped: Vec::new(),
        });
    }
    let student_ids = dedup_preserve_order(seats.into_iter().map(|s| s.student_id));
    let refs: HashMap<Uuid, Uuid> = state
        .student
        .students_by_ids(&student_ids)
        .await?
        .into_iter()
        .map(|s| (s.id, s.user_id))
        .collect();
    let mut skipped = Vec::new();
    let mut pairs: Vec<(Uuid, Uuid)> = Vec::new();
    for sid in student_ids {
        match refs.get(&sid).copied() {
            Some(uid) => pairs.push((sid, uid)),
            None => skipped.push(sid),
        }
    }
    let unique_user_ids = dedup_preserve_order(pairs.iter().map(|(_, uid)| *uid));
    let issued = state
        .identity_directory
        .reset_passwords(&unique_user_ids)
        .await?;
    let by_user: HashMap<Uuid, _> = issued.into_iter().map(|c| (c.user_id, c)).collect();
    let mut items = Vec::with_capacity(pairs.len());
    for (student_id, user_id) in pairs {
        match by_user.get(&user_id) {
            Some(cred) => items.push(ResetCredentialsItemDto {
                student_id,
                identifier: cred.identifier.clone(),
                password: cred.password.clone(),
            }),
            None => skipped.push(student_id),
        }
    }
    record_reset_audit(state, user.user_uuid()?, event_id, room_id, items.len()).await?;
    Ok(ResetCredentialsDto { items, skipped })
}
