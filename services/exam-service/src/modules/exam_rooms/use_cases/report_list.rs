use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};
use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::domain::monitor::ExamRoomActivityRef;
use crate::modules::exam_rooms::domain::reports::ExamRoomReport;
use crate::modules::exam_rooms::domain::{ExamRoom, ExamRoomSeat, ExamRoomSupervisor};
use crate::modules::exam_rooms::dtos::RoomReportSummaryDto;
use crate::modules::exam_rooms::repo;
use crate::modules::exam_schedules::{ExamSchedule, list_schedules_for_event_window};
use crate::shared::teacher_scope::has_permission;
use crate::state::ExamState;

use super::directory::resolve_staff_names_best_effort;
use super::report_context::{SlotRow, group_by, slot_summary_row, subject_names_for_row};
use super::{PERM_MANAGE_ALL, PERM_READ_ALL, PERM_TECHNICIAN, visible_rooms};

async fn load_event_schedules_and_activities(
    state: &ExamState,
    rows: &[SlotRow],
) -> Result<
    (
        HashMap<Uuid, Vec<ExamSchedule>>,
        HashMap<Uuid, Vec<ExamRoomActivityRef>>,
    ),
    ExamError,
> {
    let mut bounds: HashMap<Uuid, (DateTime<Utc>, DateTime<Utc>)> = HashMap::new();
    for r in rows {
        bounds
            .entry(r.event_id)
            .and_modify(|(lo, hi)| {
                *lo = (*lo).min(r.summary.starts_at);
                *hi = (*hi).max(r.summary.ends_at);
            })
            .or_insert((r.summary.starts_at, r.summary.ends_at));
    }
    let (mut scheds_map, mut acts_map) = (HashMap::new(), HashMap::new());
    for (event_id, (from, to)) in bounds {
        let (scheds, acts) = tokio::try_join!(
            list_schedules_for_event_window(&state.pool, event_id, from, to),
            repo::monitor_queries::list_activities_by_event(&state.pool, event_id),
        )?;
        scheds_map.insert(event_id, scheds);
        acts_map.insert(event_id, acts);
    }
    Ok((scheds_map, acts_map))
}

fn collect_visible_slot_rows(
    user: &AuthenticatedUser,
    uid: Uuid,
    rooms: Vec<ExamRoom>,
    mut slots_by_room: HashMap<Uuid, Vec<ExamRoomSupervisor>>,
    seats_by_room: &HashMap<Uuid, Vec<ExamRoomSeat>>,
    grades: &HashMap<Uuid, Uuid>,
    reports_by_slot: &HashMap<Uuid, ExamRoomReport>,
) -> Vec<SlotRow> {
    let all_access = has_permission(user, PERM_MANAGE_ALL) || has_permission(user, PERM_READ_ALL);
    let is_tech = has_permission(user, PERM_TECHNICIAN);
    let mut out = Vec::new();
    for room in rooms {
        let every = all_access || (is_tech && room.technician_user_id == Some(uid));
        let mut slots: Vec<ExamRoomSupervisor> = slots_by_room
            .remove(&room.id)
            .unwrap_or_default()
            .into_iter()
            .filter(|s| every || s.actual_user_id == Some(uid) || s.scheduled_user_id == Some(uid))
            .collect();
        slots.sort_by(|a, b| a.starts_at.cmp(&b.starts_at).then_with(|| a.id.cmp(&b.id)));
        let seats = seats_by_room.get(&room.id).map_or(&[][..], Vec::as_slice);
        let c_ids: HashSet<Uuid> = seats.iter().map(|s| s.classroom_id).collect();
        let g_ids: HashSet<Uuid> = c_ids
            .iter()
            .filter_map(|c| grades.get(c).copied())
            .collect();
        let reg = i64::try_from(seats.len()).unwrap_or(i64::MAX);
        for slot in &slots {
            out.push(slot_summary_row(
                &room,
                slot,
                reg,
                reports_by_slot.get(&slot.id),
                c_ids.clone(),
                g_ids.clone(),
            ));
        }
    }
    out
}

async fn load_slot_rows(
    state: &ExamState,
    user: &AuthenticatedUser,
    rooms: Vec<ExamRoom>,
) -> Result<Vec<SlotRow>, ExamError> {
    let uid = user.user_uuid()?;
    let room_ids: Vec<Uuid> = rooms.iter().map(|r| r.id).collect();
    let (all_slots, all_seats) = tokio::try_join!(
        repo::supervisors::list_supervisors_for_rooms(&state.pool, &room_ids),
        repo::monitor_queries::list_seats_for_rooms(&state.pool, &room_ids),
    )?;
    let slot_ids: Vec<Uuid> = all_slots.iter().map(|s| s.id).collect();
    let class_ids: Vec<Uuid> = all_seats.iter().map(|s| s.classroom_id).collect();
    let (reports_by_slot, class_rows) = tokio::try_join!(
        repo::reports::list_reports_by_slots(&state.pool, &slot_ids),
        async {
            state
                .academic
                .classrooms_by_ids(&class_ids)
                .await
                .map_err(ExamError::from)
        },
    )?;
    let slots_by_room = group_by(all_slots, |s| s.room_id);
    let seats_by_room = group_by(all_seats, |s| s.room_id);
    let grades = class_rows.into_iter().map(|c| (c.id, c.grade_id)).collect();
    Ok(collect_visible_slot_rows(
        user,
        uid,
        rooms,
        slots_by_room,
        &seats_by_room,
        &grades,
        &reports_by_slot,
    ))
}

pub(crate) async fn list_room_reports(
    state: &ExamState,
    user: &AuthenticatedUser,
    event_id: Option<Uuid>,
) -> Result<Vec<RoomReportSummaryDto>, ExamError> {
    let mut rooms = visible_rooms(&state.pool, user).await?;
    if let Some(target) = event_id {
        rooms.retain(|r| r.event_id == target);
    }
    if rooms.is_empty() {
        return Ok(Vec::new());
    }
    let rows = load_slot_rows(state, user, rooms).await?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let (scheds_map, acts_map) = load_event_schedules_and_activities(state, &rows).await?;
    let subj_ids: Vec<Uuid> = scheds_map
        .values()
        .flatten()
        .filter_map(|s| s.subject_id)
        .chain(acts_map.values().flatten().map(|a| a.subject_id))
        .collect();
    let staff_ids: Vec<Uuid> = rows.iter().filter_map(|r| r.actual_user_id).collect();
    let (subj_res, staff_names) = tokio::join!(
        state.academic.subjects_by_ids(&subj_ids),
        resolve_staff_names_best_effort(state, &staff_ids),
    );
    let subject_map: HashMap<Uuid, String> =
        subj_res?.into_iter().map(|s| (s.id, s.name)).collect();
    Ok(rows
        .into_iter()
        .map(|mut row| {
            let scheds = scheds_map.get(&row.event_id).map_or(&[][..], Vec::as_slice);
            let acts = acts_map.get(&row.event_id).map_or(&[][..], Vec::as_slice);
            row.summary.subject_names = subject_names_for_row(&row, scheds, acts, &subject_map);
            row.summary.supervisor_name = row
                .actual_user_id
                .and_then(|id| staff_names.get(&id).cloned());
            row.summary
        })
        .collect())
}
