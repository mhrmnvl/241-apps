use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};
use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::domain::{ExamRoom, ExamRoomSupervisor};
use crate::modules::exam_rooms::dtos::{RoomFieldNoteDto, RoomOverviewDto};
use crate::modules::exam_rooms::repo;
use crate::state::ExamState;

use super::directory::{resolve_staff_names_best_effort, resolve_student_directory};
use super::visible_rooms;

pub(crate) async fn list_rooms_overview(
    state: &ExamState,
    user: &AuthenticatedUser,
    event_id: Option<Uuid>,
    now: DateTime<Utc>,
) -> Result<Vec<RoomOverviewDto>, ExamError> {
    let mut rooms = visible_rooms(&state.pool, user).await?;
    if let Some(target) = event_id {
        rooms.retain(|r| r.event_id == target);
    }
    if rooms.is_empty() {
        return Ok(Vec::new());
    }
    let room_ids: Vec<Uuid> = rooms.iter().map(|r| r.id).collect();
    let (active_slots, seat_counts) = tokio::try_join!(
        repo::supervisor_queries::list_supervisors_at(&state.pool, &room_ids, now),
        repo::monitor_queries::count_seats_by_rooms(&state.pool, &room_ids),
    )?;
    let mut slot_by_room: HashMap<Uuid, ExamRoomSupervisor> = HashMap::new();
    for slot in active_slots {
        slot_by_room.entry(slot.room_id).or_insert(slot);
    }
    let staff_ids = collect_overview_staff_ids(&rooms, &slot_by_room);
    let names = resolve_staff_names_best_effort(state, &staff_ids).await;
    Ok(rooms
        .into_iter()
        .map(|room| {
            let slot = slot_by_room.get(&room.id);
            let registered = seat_counts.get(&room.id).copied().unwrap_or(0);
            RoomOverviewDto {
                id: room.id,
                event_id: room.event_id,
                code: room.code,
                name: room.name,
                building: room.building,
                capacity: room.capacity,
                registered_count: registered,
                technician_name: room
                    .technician_user_id
                    .and_then(|id| names.get(&id).cloned()),
                current_supervisor_name: slot
                    .and_then(|s| s.actual_user_id)
                    .and_then(|id| names.get(&id).cloned()),
                is_substituted: slot.is_some_and(|s| s.actual_user_id != s.scheduled_user_id),
                is_active_now: slot.is_some() && registered > 0,
            }
        })
        .collect())
}

fn collect_overview_staff_ids(
    rooms: &[ExamRoom],
    slots: &HashMap<Uuid, ExamRoomSupervisor>,
) -> Vec<Uuid> {
    let mut ids: HashSet<Uuid> = rooms.iter().filter_map(|r| r.technician_user_id).collect();
    for slot in slots.values() {
        if let Some(uid) = slot.actual_user_id {
            ids.insert(uid);
        }
        if let Some(uid) = slot.scheduled_user_id {
            ids.insert(uid);
        }
    }
    ids.into_iter().collect()
}

pub(crate) async fn list_field_notes(
    state: &ExamState,
    user: &AuthenticatedUser,
    slot_ids: Option<Vec<Uuid>>,
    now: DateTime<Utc>,
) -> Result<Vec<RoomFieldNoteDto>, ExamError> {
    let rooms = visible_rooms(&state.pool, user).await?;
    if rooms.is_empty() {
        return Ok(Vec::new());
    }
    let visible_names: HashMap<Uuid, String> = rooms.into_iter().map(|r| (r.id, r.name)).collect();
    let target_slots = if let Some(ids) = slot_ids {
        ids
    } else {
        let room_ids: Vec<Uuid> = visible_names.keys().copied().collect();
        repo::supervisor_queries::list_supervisors_at(&state.pool, &room_ids, now)
            .await?
            .into_iter()
            .map(|s| s.id)
            .collect()
    };
    let rows: Vec<_> =
        repo::report_field_notes::list_field_notes_for_slots(&state.pool, &target_slots)
            .await?
            .into_iter()
            .filter(|row| visible_names.contains_key(&row.room_id))
            .collect();
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let student_ids: Vec<Uuid> = rows.iter().map(|r| r.note.student_id).collect();
    let students = resolve_student_directory(state, &student_ids).await?;
    Ok(rows
        .into_iter()
        .map(|row| RoomFieldNoteDto {
            id: row.note.id,
            room_id: row.room_id,
            room_name: visible_names.get(&row.room_id).cloned().unwrap_or_default(),
            slot_id: row.supervisor_slot_id,
            student_id: row.note.student_id,
            student_name: students
                .get(&row.note.student_id)
                .and_then(|s| s.name.clone()),
            session_id: row.note.session_id,
            category: row.note.category,
            note: row.note.note,
            recorded_at: row.note.created_at,
        })
        .collect())
}
