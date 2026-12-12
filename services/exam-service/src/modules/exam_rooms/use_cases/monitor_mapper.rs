use std::collections::HashMap;

use jiff::Timestamp;
use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::modules::exam_activities::ExamDeliveryMode;
use crate::modules::exam_rooms::domain::monitor::{
    MonitorSessionRecord, SessionEventSummary, exam_window_of,
};
use crate::modules::exam_rooms::domain::{ExamRoom, ExamRoomSupervisor, room_scope};
use crate::modules::exam_rooms::dtos::{
    RoomMonitorAbsenceDto, RoomMonitorLastEventDto, RoomMonitorParticipantDto, RoomMonitorRoomDto,
    RoomMonitorSessionDto, RoomMonitorTokenDto, RoomMonitorWindowDto,
};
use crate::modules::exam_schedules::ExamSchedule;
use crate::shared::access_code::derive_access_code;
use crate::shared::teacher_scope::has_permission;
use crate::state::ExamState;

use super::directory::StudentDirectoryEntry;
use super::monitor_roster::RosterEntry;
use super::{PERM_MANAGE_ALL, PERM_READ_ALL, PERM_SUPERVISE, PERM_TECHNICIAN};

pub(crate) async fn resolve_slice_numbers(
    state: &ExamState,
    slice: &[&RosterEntry],
    semester_by_schedule: &HashMap<Uuid, Uuid>,
    fallback_semester_id: Option<Uuid>,
) -> HashMap<Uuid, String> {
    let mut by_sem: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for row in slice {
        let sem = row
            .schedule_id
            .and_then(|sid| semester_by_schedule.get(&sid).copied())
            .or(fallback_semester_id);
        if let Some(sem_id) = sem {
            by_sem.entry(sem_id).or_default().push(row.seat.student_id);
        }
    }
    let mut numbers = HashMap::new();
    for (sem_id, student_ids) in by_sem {
        if let Ok(found) = state
            .student
            .lookup_participant_numbers(&student_ids, sem_id)
            .await
        {
            numbers.extend(found);
        }
    }
    numbers
}

fn to_session_dto(
    sess: &MonitorSessionRecord,
    schedule_ends_at: Timestamp,
    events: &HashMap<Uuid, SessionEventSummary>,
) -> RoomMonitorSessionDto {
    let last_event = events.get(&sess.id).map(|e| RoomMonitorLastEventDto {
        event_type: e.event_type.clone(),
        occurred_at: e.occurred_at,
        detail: e.detail.clone(),
    });
    RoomMonitorSessionDto {
        session_id: sess.id,
        status: sess.status,
        started_at: sess.started_at,
        deadline: sess.deadline,
        schedule_ends_at,
        submitted_at: sess.submitted_at,
        extra_minutes: sess.extra_minutes,
        answered_count: sess.synced_answer_count.saturating_add(sess.unsynced_count),
        synced_answer_count: sess.synced_answer_count,
        unsynced_count: sess.unsynced_count,
        last_seen_at: sess.last_seen_at,
        battery_level: sess.last_battery_level,
        is_charging: sess.is_charging,
        dnd_granted: sess.dnd_granted,
        lock_task_active: sess.lock_task_active,
        battery_unrestricted: sess.battery_unrestricted,
        kiosk_mode: sess.kiosk_mode.clone(),
        client: sess.client.clone(),
        violation_count: sess.violation_count,
        locked_by_violation: sess.locked_by_violation,
        requires_token_reentry: sess.requires_token_reentry,
        last_event,
    }
}

pub(crate) fn to_participant_dto(
    row: &RosterEntry,
    students: &HashMap<Uuid, StudentDirectoryEntry>,
    classrooms: &HashMap<Uuid, Option<String>>,
    numbers: &HashMap<Uuid, String>,
    events: &HashMap<Uuid, SessionEventSummary>,
) -> RoomMonitorParticipantDto {
    let student = students.get(&row.seat.student_id);
    let session = row
        .session
        .as_ref()
        .zip(row.schedule_ends_at)
        .map(|(sess, ends_at)| to_session_dto(sess, ends_at, events));
    RoomMonitorParticipantDto {
        seat_number: row.seat.seat_number,
        student_id: row.seat.student_id,
        participant_number: numbers.get(&row.seat.student_id).cloned(),
        student_name: student.and_then(|s| s.name.clone()),
        nis: student.map(|s| s.nis.clone()),
        classroom_name: classrooms.get(&row.seat.classroom_id).cloned().flatten(),
        subject_name: row.subject_name.clone(),
        package_title: row.package_title.clone(),
        schedule_id: row
            .schedule_id
            .map_or_else(String::new, |id| id.to_string()),
        total_questions: row.total_questions,
        offline: row.offline,
        session,
        absence: row.absence.as_ref().map(|a| RoomMonitorAbsenceDto {
            reason: a.reason,
            note: a.note.clone(),
        }),
    }
}

pub(crate) fn token_for(
    state: &ExamState,
    user: &AuthenticatedUser,
    room: &ExamRoom,
    now: Timestamp,
) -> Option<RoomMonitorTokenDto> {
    let allowed = has_permission(user, PERM_MANAGE_ALL)
        || has_permission(user, PERM_READ_ALL)
        || has_permission(user, PERM_SUPERVISE)
        || has_permission(user, PERM_TECHNICIAN);
    if !allowed {
        return None;
    }
    let derived = derive_access_code(
        &state.access_code_secret,
        &room_scope(room.id),
        room.token_rotation,
        now,
    );
    Some(RoomMonitorTokenDto {
        access_code: derived.code,
        expires_at: derived.expires_at,
        rotation: room.token_rotation,
    })
}

pub(crate) fn build_room_meta(
    room: &ExamRoom,
    slot: Option<&ExamRoomSupervisor>,
    staff_names: &HashMap<Uuid, String>,
) -> RoomMonitorRoomDto {
    RoomMonitorRoomDto {
        id: room.id,
        event_id: room.event_id,
        code: room.code.clone(),
        name: room.name.clone(),
        capacity: room.capacity,
        technician_name: room
            .technician_user_id
            .and_then(|id| staff_names.get(&id).cloned()),
        current_supervisor_name: slot
            .and_then(|s| s.actual_user_id)
            .and_then(|id| staff_names.get(&id).cloned()),
        scheduled_supervisor_name: slot
            .and_then(|s| s.scheduled_user_id)
            .and_then(|id| staff_names.get(&id).cloned()),
        is_substituted: slot.is_some_and(|s| s.actual_user_id != s.scheduled_user_id),
    }
}

pub(crate) fn page_bounds(total: usize, page: i64, limit: i64) -> (usize, usize) {
    let start = usize::try_from((page - 1).saturating_mul(limit))
        .unwrap_or(usize::MAX)
        .min(total);
    let end = start
        .saturating_add(usize::try_from(limit).unwrap_or(usize::MAX))
        .min(total);
    (start, end)
}

pub(crate) fn monitor_window(schedules: &[ExamSchedule]) -> Option<RoomMonitorWindowDto> {
    let online: Vec<&ExamSchedule> = schedules
        .iter()
        .filter(|s| s.delivery_mode != ExamDeliveryMode::Offline)
        .collect();
    exam_window_of(&online, |s| s.starts_at, |s| s.ends_at)
        .map(|(starts_at, ends_at)| RoomMonitorWindowDto { starts_at, ends_at })
}
