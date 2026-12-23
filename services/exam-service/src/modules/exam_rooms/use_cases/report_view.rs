use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::modules::exam_rooms::domain::monitor::{ExamRoomActivityRef, MonitorSessionRecord};
use crate::modules::exam_rooms::domain::reports::{ExamRoomFieldNote, ExamRoomReportAbsence};
use crate::modules::exam_rooms::domain::{ExamRoomSeat, ExamSessionAuditLog};
use crate::modules::exam_rooms::dtos::{RoomReportDto, RoomReportSlotDto};
use crate::modules::exam_rooms::repo;
use crate::modules::exam_schedules::{ExamSchedule, list_schedules_for_event_window};
use crate::state::ExamState;

use super::directory::{StudentDirectoryEntry, resolve_student_directory};
use super::report_context::{ReportContext, load_report_context};
use super::report_schedules::{
    ScheduleRowLookups, build_schedule_rows, map_report_absences, map_report_audits,
    map_report_field_notes, partition_slot_schedules,
};

struct ReportData {
    seats: Vec<ExamRoomSeat>,
    sessions: Vec<MonitorSessionRecord>,
    overlapping: Vec<ExamSchedule>,
    event_activities: Vec<ExamRoomActivityRef>,
    absences: Vec<ExamRoomReportAbsence>,
    field_notes: Vec<ExamRoomFieldNote>,
    all_audits: Vec<ExamSessionAuditLog>,
}

struct ReportLookups {
    students: HashMap<Uuid, StudentDirectoryEntry>,
    class_names: HashMap<Uuid, Option<String>>,
    class_grades: HashMap<Uuid, Uuid>,
    seated_by_grade: HashMap<Uuid, i64>,
}

async fn load_report_data(state: &ExamState, ctx: &ReportContext) -> Result<ReportData, AppError> {
    let (seats, sessions, overlapping, event_activities, absences, field_notes, all_audits) = tokio::try_join!(
        repo::seats::list_seats_by_room(&state.pool, ctx.room.id),
        repo::monitor_sessions::list_sessions_by_room(&state.pool, ctx.room.id),
        list_schedules_for_event_window(
            &state.pool,
            ctx.room.event_id,
            ctx.slot.starts_at,
            ctx.slot.ends_at,
        ),
        repo::monitor_queries::list_activities_by_event(&state.pool, ctx.room.event_id),
        repo::report_absences::list_absences_by_report(&state.pool, ctx.report.id),
        repo::report_field_notes::list_field_notes_by_report(&state.pool, ctx.report.id),
        repo::audit::list_audit_logs_by_room(&state.pool, ctx.room.id),
    )?;
    Ok(ReportData {
        seats,
        sessions,
        overlapping,
        event_activities,
        absences,
        field_notes,
        all_audits,
    })
}

async fn load_report_lookups(
    state: &ExamState,
    data: &ReportData,
    room_classes: &HashSet<Uuid>,
) -> Result<ReportLookups, AppError> {
    let class_ids: Vec<Uuid> = room_classes.iter().copied().collect();
    let student_ids: Vec<Uuid> = data
        .seats
        .iter()
        .map(|s| s.student_id)
        .chain(data.absences.iter().map(|a| a.student_id))
        .chain(data.field_notes.iter().map(|f| f.student_id))
        .collect();
    let (students, class_rows) =
        tokio::try_join!(resolve_student_directory(state, &student_ids), async {
            state
                .academic
                .classrooms_by_ids(&class_ids)
                .await
                .map_err(AppError::from)
        },)?;
    let class_names = class_rows.iter().map(|c| (c.id, c.name.clone())).collect();
    let class_grades: HashMap<Uuid, Uuid> = class_rows.iter().map(|c| (c.id, c.grade_id)).collect();
    let mut seated_by_grade: HashMap<Uuid, i64> = HashMap::new();
    for seat in &data.seats {
        if let Some(&gid) = class_grades.get(&seat.classroom_id) {
            *seated_by_grade.entry(gid).or_insert(0) += 1;
        }
    }
    Ok(ReportLookups {
        students,
        class_names,
        class_grades,
        seated_by_grade,
    })
}

fn assemble_report_dto(
    ctx: ReportContext,
    data: ReportData,
    lookups: &ReportLookups,
    schedules: &[ExamSchedule],
    derived: &[ExamRoomActivityRef],
    subject_names: &HashMap<Uuid, String>,
) -> RoomReportDto {
    let offline_kinds: HashMap<Uuid, _> = data
        .event_activities
        .iter()
        .map(|a| (a.id, a.offline_kind))
        .collect();
    let schedule_ids: HashSet<Uuid> = schedules.iter().map(|s| s.id).collect();
    let schedule_dtos = build_schedule_rows(
        schedules,
        derived,
        &ScheduleRowLookups {
            seats: &data.seats,
            sessions: &data.sessions,
            absences: &data.absences,
            class_names: &lookups.class_names,
            class_grades: &lookups.class_grades,
            seated_by_grade: &lookups.seated_by_grade,
            subject_names,
            offline_kinds: &offline_kinds,
        },
    );
    RoomReportDto {
        report_id: ctx.report.id,
        room_id: ctx.report.room_id,
        slot_id: ctx.report.supervisor_slot_id,
        status: ctx.report.status,
        condition: ctx.report.condition,
        incident_notes: ctx.report.incident_notes,
        submitted_at: ctx.report.submitted_at,
        verified_at: ctx.report.verified_at,
        has_attachment: ctx.report.attachment.is_some(),
        attachment_name: ctx.report.attachment.map(|a| a.original_name),
        slot: RoomReportSlotDto {
            starts_at: ctx.slot.starts_at,
            ends_at: ctx.slot.ends_at,
        },
        schedules: schedule_dtos,
        absences: map_report_absences(data.absences, &schedule_ids, &lookups.students),
        field_notes: map_report_field_notes(data.field_notes, &lookups.students),
        audit_logs: map_report_audits(data.all_audits, &ctx.slot),
    }
}

pub(crate) async fn get_room_report(
    state: &ExamState,
    user: &AuthenticatedUser,
    room_id: Uuid,
    slot_id: Uuid,
) -> Result<RoomReportDto, AppError> {
    let ctx = load_report_context(&state.pool, user, room_id, slot_id).await?;
    let data = load_report_data(state, &ctx).await?;
    let room_classes: HashSet<Uuid> = data.seats.iter().map(|s| s.classroom_id).collect();
    let (schedules, scheduled_act_ids) =
        partition_slot_schedules(&data.overlapping, &room_classes, &ctx.slot);
    let lookups = load_report_lookups(state, &data, &room_classes).await?;
    let derived: Vec<ExamRoomActivityRef> = data
        .event_activities
        .iter()
        .filter(|a| {
            a.starts_at < ctx.slot.ends_at
                && a.ends_at > ctx.slot.starts_at
                && !scheduled_act_ids.contains(&a.id)
                && lookups.seated_by_grade.contains_key(&a.grade_id)
        })
        .cloned()
        .collect();
    let subj_ids: Vec<Uuid> = schedules
        .iter()
        .filter_map(|s| s.subject_id)
        .chain(derived.iter().map(|a| a.subject_id))
        .collect();
    let subject_names: HashMap<Uuid, String> = state
        .academic
        .subjects_by_ids(&subj_ids)
        .await?
        .into_iter()
        .map(|s| (s.id, s.name))
        .collect();
    Ok(assemble_report_dto(
        ctx,
        data,
        &lookups,
        &schedules,
        &derived,
        &subject_names,
    ))
}
