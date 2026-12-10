use std::collections::HashMap;

use chrono::{DateTime, Utc};
use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::domain::monitor::{MonitorStatus, clamp_monitor_limit};
use crate::modules::exam_rooms::domain::{ExamRoom, ExamRoomSupervisor};
use crate::modules::exam_rooms::dtos::{
    RoomMonitorMetaDto, RoomMonitorQuery, RoomMonitorResponseDto,
};
use crate::modules::exam_rooms::repo;
use crate::modules::exam_schedules::ExamSchedule;
use crate::state::ExamState;

use super::RoomAccessService;
use super::directory::{
    StudentDirectoryEntry, resolve_staff_names_best_effort, resolve_student_directory,
};
use super::monitor_mapper::{
    build_room_meta, monitor_window, page_bounds, resolve_slice_numbers, to_participant_dto,
    token_for,
};
use super::monitor_roster::{
    RosterEntry, build_roster, matches_search, matches_status, summarise_roster,
};
use super::monitor_slot::{load_room_schedules, load_slot_absences, resolve_slot};

struct MonitorContext {
    room: ExamRoom,
    slot: Option<ExamRoomSupervisor>,
    schedules: Vec<ExamSchedule>,
    roster: Vec<RosterEntry>,
    students: HashMap<Uuid, StudentDirectoryEntry>,
    classrooms: HashMap<Uuid, Option<String>>,
    fallback_semester_id: Option<Uuid>,
}

async fn load_monitor_context(
    state: &ExamState,
    user: &AuthenticatedUser,
    room_id: Uuid,
    slot_id: Option<Uuid>,
    now: DateTime<Utc>,
) -> Result<MonitorContext, ExamError> {
    let room = RoomAccessService::new(&state.pool)
        .assert_can_view(user, room_id)
        .await?;
    let slot = resolve_slot(state, user, &room, slot_id, now).await?;
    let (seats, schedules, sessions, absences, event) = tokio::try_join!(
        repo::seats::list_seats_by_room(&state.pool, room_id),
        load_room_schedules(state, room.event_id, slot.as_ref(), now),
        repo::monitor_sessions::list_sessions_by_room(&state.pool, room_id),
        load_slot_absences(state, room_id, slot.as_ref()),
        repo::events::find_event_by_id(&state.pool, room.event_id),
    )?;
    let student_ids: Vec<Uuid> = seats.iter().map(|s| s.student_id).collect();
    let classroom_ids: Vec<Uuid> = seats.iter().map(|s| s.classroom_id).collect();
    let subject_ids: Vec<Uuid> = schedules.iter().filter_map(|s| s.subject_id).collect();
    let pkg_ids: Vec<Uuid> = schedules.iter().filter_map(|s| s.package_id).collect();
    let (students, class_rows, subj_rows, q_counts) = tokio::try_join!(
        resolve_student_directory(state, &student_ids),
        async {
            state
                .academic
                .classrooms_by_ids(&classroom_ids)
                .await
                .map_err(ExamError::from)
        },
        async {
            state
                .academic
                .subjects_by_ids(&subject_ids)
                .await
                .map_err(ExamError::from)
        },
        repo::monitor_queries::count_questions_by_packages(&state.pool, &pkg_ids),
    )?;
    let classrooms = class_rows.into_iter().map(|c| (c.id, c.name)).collect();
    let subjects = subj_rows.into_iter().map(|s| (s.id, s.name)).collect();
    let roster = build_roster(
        seats, &schedules, sessions, &absences, &subjects, &q_counts, now,
    );
    Ok(MonitorContext {
        room,
        slot,
        schedules,
        roster,
        students,
        classrooms,
        fallback_semester_id: event.map(|e| e.semester_id),
    })
}

async fn build_monitor_page(
    state: &ExamState,
    user: &AuthenticatedUser,
    ctx: &MonitorContext,
    filtered: &[&RosterEntry],
    page: i64,
    limit: i64,
    now: DateTime<Utc>,
) -> Result<RoomMonitorResponseDto, ExamError> {
    let (start, end) = page_bounds(filtered.len(), page, limit);
    let slice = &filtered[start..end];
    let sess_ids: Vec<Uuid> = slice
        .iter()
        .filter_map(|r| r.session.as_ref().map(|s| s.id))
        .collect();
    let sem_map: HashMap<Uuid, Uuid> = ctx
        .schedules
        .iter()
        .map(|s| (s.id, s.semester_id))
        .collect();
    let staff_ids: Vec<Uuid> = [
        ctx.room.technician_user_id,
        ctx.slot.as_ref().and_then(|s| s.actual_user_id),
        ctx.slot.as_ref().and_then(|s| s.scheduled_user_id),
    ]
    .into_iter()
    .flatten()
    .collect();
    let (events, numbers, staff_names) = tokio::join!(
        repo::monitor_sessions::list_latest_session_events(&state.pool, &sess_ids),
        resolve_slice_numbers(state, slice, &sem_map, ctx.fallback_semester_id),
        resolve_staff_names_best_effort(state, &staff_ids),
    );
    let events = events?;
    let data = slice
        .iter()
        .map(|row| to_participant_dto(row, &ctx.students, &ctx.classrooms, &numbers, &events))
        .collect();
    Ok(RoomMonitorResponseDto::ok(
        data,
        RoomMonitorMetaDto {
            page,
            limit,
            total: i64::try_from(filtered.len()).unwrap_or(i64::MAX),
            server_time: now,
            room: build_room_meta(&ctx.room, ctx.slot.as_ref(), &staff_names),
            token: token_for(state, user, &ctx.room, now),
            window: monitor_window(&ctx.schedules),
            summary: summarise_roster(&ctx.roster, now),
        },
    ))
}

pub(crate) async fn get_room_monitor(
    state: &ExamState,
    user: &AuthenticatedUser,
    room_id: Uuid,
    query: RoomMonitorQuery,
    now: DateTime<Utc>,
) -> Result<RoomMonitorResponseDto, ExamError> {
    let ctx = load_monitor_context(state, user, room_id, query.slot_id, now).await?;
    let status_filter = query.status.unwrap_or(MonitorStatus::All);
    let filtered: Vec<&RosterEntry> = ctx
        .roster
        .iter()
        .filter(|row| {
            matches_status(row, status_filter)
                && query
                    .classroom_id
                    .is_none_or(|cid| row.seat.classroom_id == cid)
                && matches_search(
                    query.search.as_deref(),
                    ctx.students.get(&row.seat.student_id),
                )
        })
        .collect();
    let page = query.page.unwrap_or(1).max(1);
    let limit = clamp_monitor_limit(query.limit);
    build_monitor_page(state, user, &ctx, &filtered, page, limit, now).await
}
