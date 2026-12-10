use std::collections::{HashMap, HashSet};

use uuid::Uuid;

use crate::modules::exam_activities::{ExamDeliveryMode, ExamOfflineKind};
use crate::modules::exam_rooms::domain::monitor::{ExamRoomActivityRef, MonitorSessionRecord};
use crate::modules::exam_rooms::domain::reports::{ExamRoomFieldNote, ExamRoomReportAbsence};
use crate::modules::exam_rooms::domain::{
    ExamRoomSeat, ExamRoomSupervisor, ExamSessionAuditLog, ExamSessionStatus,
};
use crate::modules::exam_rooms::dtos::{
    ReportAbsenceDto, ReportAuditDto, ReportFieldNoteDto, ReportScheduleDto,
};
use crate::modules::exam_schedules::ExamSchedule;

use super::directory::StudentDirectoryEntry;

pub(crate) struct ScheduleRowLookups<'a> {
    pub(crate) seats: &'a [ExamRoomSeat],
    pub(crate) sessions: &'a [MonitorSessionRecord],
    pub(crate) absences: &'a [ExamRoomReportAbsence],
    pub(crate) class_names: &'a HashMap<Uuid, Option<String>>,
    pub(crate) class_grades: &'a HashMap<Uuid, Uuid>,
    pub(crate) seated_by_grade: &'a HashMap<Uuid, i64>,
    pub(crate) subject_names: &'a HashMap<Uuid, String>,
    pub(crate) offline_kinds: &'a HashMap<Uuid, Option<ExamOfflineKind>>,
}

fn schedule_row_dto(s: &ExamSchedule, ctx: &ScheduleRowLookups<'_>) -> ReportScheduleDto {
    let in_class: HashSet<Uuid> = ctx
        .seats
        .iter()
        .filter(|seat| seat.classroom_id == s.classroom_id)
        .map(|seat| seat.student_id)
        .collect();
    let class_sessions: Vec<&MonitorSessionRecord> = ctx
        .sessions
        .iter()
        .filter(|sess| sess.schedule_id == s.id && in_class.contains(&sess.student_id))
        .collect();
    let sessionless = s.delivery_mode == ExamDeliveryMode::Offline || s.package_id.is_none();
    let submitted = class_sessions
        .iter()
        .filter(|sess| sess.status != ExamSessionStatus::InProgress)
        .count();
    let absent_count = ctx
        .absences
        .iter()
        .filter(|a| a.schedule_id == s.id)
        .count();
    ReportScheduleDto {
        schedule_id: Some(s.id),
        activity_id: s.activity_id,
        delivery_mode: s.delivery_mode,
        offline_kind: s
            .activity_id
            .and_then(|aid| ctx.offline_kinds.get(&aid).copied().flatten()),
        package_title: s.package_title.clone(),
        grade_id: ctx.class_grades.get(&s.classroom_id).copied(),
        subject_name: s
            .subject_id
            .and_then(|id| ctx.subject_names.get(&id).cloned()),
        classroom_name: ctx.class_names.get(&s.classroom_id).cloned().flatten(),
        starts_at: s.starts_at,
        ends_at: s.ends_at,
        registered_count: i64::try_from(in_class.len()).unwrap_or(i64::MAX),
        started_count: (!sessionless)
            .then_some(i64::try_from(class_sessions.len()).unwrap_or(i64::MAX)),
        submitted_count: (!sessionless).then_some(i64::try_from(submitted).unwrap_or(i64::MAX)),
        absent_count: i64::try_from(absent_count).unwrap_or(i64::MAX),
    }
}

pub(crate) fn build_schedule_rows(
    schedules: &[ExamSchedule],
    derived: &[ExamRoomActivityRef],
    ctx: &ScheduleRowLookups<'_>,
) -> Vec<ReportScheduleDto> {
    let mut rows: Vec<ReportScheduleDto> =
        schedules.iter().map(|s| schedule_row_dto(s, ctx)).collect();
    for act in derived {
        rows.push(ReportScheduleDto {
            schedule_id: None,
            activity_id: Some(act.id),
            delivery_mode: act.delivery_mode,
            offline_kind: act.offline_kind,
            package_title: None,
            grade_id: Some(act.grade_id),
            subject_name: ctx.subject_names.get(&act.subject_id).cloned(),
            classroom_name: None,
            starts_at: act.starts_at,
            ends_at: act.ends_at,
            registered_count: ctx.seated_by_grade.get(&act.grade_id).copied().unwrap_or(0),
            started_count: None,
            submitted_count: None,
            absent_count: 0,
        });
    }
    rows.sort_by(|a, b| {
        a.starts_at
            .cmp(&b.starts_at)
            .then_with(|| a.schedule_id.cmp(&b.schedule_id))
            .then_with(|| a.activity_id.cmp(&b.activity_id))
    });
    rows
}

pub(crate) fn map_report_absences(
    absences: Vec<ExamRoomReportAbsence>,
    schedule_ids: &HashSet<Uuid>,
    students: &HashMap<Uuid, StudentDirectoryEntry>,
) -> Vec<ReportAbsenceDto> {
    absences
        .into_iter()
        .filter(|a| schedule_ids.contains(&a.schedule_id))
        .map(|a| {
            let st = students.get(&a.student_id);
            ReportAbsenceDto {
                id: a.id,
                student_id: a.student_id,
                student_name: st.and_then(|s| s.name.clone()),
                nis: st.map(|s| s.nis.clone()),
                schedule_id: a.schedule_id,
                reason: a.reason,
                note: a.note,
                updated_at: a.updated_at,
            }
        })
        .collect()
}

pub(crate) fn map_report_field_notes(
    field_notes: Vec<ExamRoomFieldNote>,
    students: &HashMap<Uuid, StudentDirectoryEntry>,
) -> Vec<ReportFieldNoteDto> {
    field_notes
        .into_iter()
        .map(|f| ReportFieldNoteDto {
            id: f.id,
            student_id: f.student_id,
            student_name: students.get(&f.student_id).and_then(|s| s.name.clone()),
            session_id: f.session_id,
            category: f.category,
            note: f.note,
            recorded_at: f.created_at,
        })
        .collect()
}

pub(crate) fn map_report_audits(
    all_audits: Vec<ExamSessionAuditLog>,
    slot: &ExamRoomSupervisor,
) -> Vec<ReportAuditDto> {
    all_audits
        .into_iter()
        .filter(|a| a.created_at >= slot.starts_at && a.created_at < slot.ends_at)
        .map(|a| ReportAuditDto {
            id: a.id,
            session_id: a.session_id,
            action: a.action,
            actor_id: a.actor_id,
            reason: a.reason,
            metadata: a.metadata,
            created_at: a.created_at,
        })
        .collect()
}

pub(crate) fn partition_slot_schedules(
    overlapping: &[ExamSchedule],
    room_classes: &HashSet<Uuid>,
    slot: &ExamRoomSupervisor,
) -> (Vec<ExamSchedule>, HashSet<Uuid>) {
    let schedules = overlapping
        .iter()
        .filter(|s| {
            room_classes.contains(&s.classroom_id)
                && s.starts_at >= slot.starts_at
                && s.starts_at < slot.ends_at
        })
        .cloned()
        .collect();
    let scheduled_act_ids = overlapping
        .iter()
        .filter(|s| room_classes.contains(&s.classroom_id))
        .filter_map(|s| s.activity_id)
        .collect();
    (schedules, scheduled_act_ids)
}
