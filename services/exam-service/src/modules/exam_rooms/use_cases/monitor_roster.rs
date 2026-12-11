use std::collections::HashMap;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::modules::exam_activities::ExamDeliveryMode;
use crate::modules::exam_rooms::domain::monitor::{
    MonitorSessionRecord, MonitorStatus, is_offline_or_unsynced, schedule_to_show,
};
use crate::modules::exam_rooms::domain::reports::ExamRoomReportAbsence;
use crate::modules::exam_rooms::domain::{ExamRoomSeat, ExamSessionStatus};
use crate::modules::exam_rooms::dtos::RoomMonitorSummaryDto;
use crate::modules::exam_schedules::ExamSchedule;

use super::directory::StudentDirectoryEntry;

pub(crate) struct RosterEntry {
    pub(crate) seat: ExamRoomSeat,
    pub(crate) schedule_id: Option<Uuid>,
    pub(crate) schedule_ends_at: Option<DateTime<Utc>>,
    pub(crate) package_title: String,
    pub(crate) subject_name: Option<String>,
    pub(crate) total_questions: i32,
    pub(crate) offline: bool,
    pub(crate) session: Option<MonitorSessionRecord>,
    pub(crate) absence: Option<ExamRoomReportAbsence>,
}

fn build_single_entry(
    seat: ExamRoomSeat,
    candidates: &[&ExamSchedule],
    sessions: &mut HashMap<(Uuid, Uuid), MonitorSessionRecord>,
    absences: &[ExamRoomReportAbsence],
    subject_names: &HashMap<Uuid, String>,
    question_counts: &HashMap<Uuid, i32>,
    now: DateTime<Utc>,
) -> RosterEntry {
    let chosen = schedule_to_show(
        candidates,
        |s| s.starts_at,
        |s| s.ends_at,
        |s| sessions.get(&(s.id, seat.student_id)).map(|row| row.status),
        now,
    )
    .copied();
    let session = chosen.and_then(|s| sessions.remove(&(s.id, seat.student_id)));
    let absence = if session.is_some() {
        None
    } else {
        chosen.and_then(|s| {
            absences
                .iter()
                .find(|a| a.student_id == seat.student_id && a.schedule_id == s.id)
                .cloned()
        })
    };
    RosterEntry {
        schedule_id: session
            .as_ref()
            .map(|s| s.schedule_id)
            .or(chosen.map(|s| s.id)),
        schedule_ends_at: chosen.map(|s| s.ends_at),
        package_title: chosen
            .and_then(|s| s.package_title.clone())
            .unwrap_or_default(),
        subject_name: chosen
            .and_then(|s| s.subject_id)
            .and_then(|id| subject_names.get(&id).cloned()),
        total_questions: chosen
            .and_then(|s| s.package_id)
            .and_then(|pid| question_counts.get(&pid).copied())
            .unwrap_or(0),
        offline: chosen.is_some_and(|s| s.delivery_mode == ExamDeliveryMode::Offline),
        seat,
        session,
        absence,
    }
}

pub(crate) fn build_roster(
    seats: Vec<ExamRoomSeat>,
    schedules: &[ExamSchedule],
    sessions: Vec<MonitorSessionRecord>,
    absences: &[ExamRoomReportAbsence],
    subject_names: &HashMap<Uuid, String>,
    question_counts: &HashMap<Uuid, i32>,
    now: DateTime<Utc>,
) -> Vec<RosterEntry> {
    let mut by_key: HashMap<(Uuid, Uuid), MonitorSessionRecord> = sessions
        .into_iter()
        .map(|s| ((s.schedule_id, s.student_id), s))
        .collect();
    let mut by_class: HashMap<Uuid, Vec<&ExamSchedule>> = HashMap::new();
    for s in schedules {
        by_class.entry(s.classroom_id).or_default().push(s);
    }
    let mut roster: Vec<RosterEntry> = seats
        .into_iter()
        .map(|seat| {
            let candidates = by_class
                .get(&seat.classroom_id)
                .map_or(&[][..], Vec::as_slice);
            build_single_entry(
                seat,
                candidates,
                &mut by_key,
                absences,
                subject_names,
                question_counts,
                now,
            )
        })
        .collect();
    roster.sort_by(|a, b| {
        a.seat
            .seat_number
            .cmp(&b.seat.seat_number)
            .then_with(|| a.seat.student_id.cmp(&b.seat.student_id))
    });
    roster
}

pub(crate) fn summarise_roster(
    roster: &[RosterEntry],
    now: DateTime<Utc>,
) -> RoomMonitorSummaryDto {
    let mut summary = RoomMonitorSummaryDto {
        total_registered: i64::try_from(roster.len()).unwrap_or(i64::MAX),
        not_started_count: 0,
        in_progress_count: 0,
        offline_or_unsynced_count: 0,
        locked_or_violation_count: 0,
        finished_count: 0,
        absent_marked_count: 0,
    };
    for row in roster {
        if row.absence.is_some() {
            summary.absent_marked_count += 1;
        }
        let Some(ref sess) = row.session else {
            if !row.offline {
                summary.not_started_count += 1;
            }
            continue;
        };
        if sess.status == ExamSessionStatus::InProgress {
            summary.in_progress_count += 1;
        } else {
            summary.finished_count += 1;
        }
        if is_offline_or_unsynced(sess.status, sess.unsynced_count, sess.last_seen_at, now) {
            summary.offline_or_unsynced_count += 1;
        }
        if sess.locked_by_violation || sess.requires_token_reentry {
            summary.locked_or_violation_count += 1;
        }
    }
    summary
}

pub(crate) fn matches_status(row: &RosterEntry, status: MonitorStatus) -> bool {
    match status {
        MonitorStatus::All => true,
        MonitorStatus::NotStarted => row.session.is_none() && !row.offline,
        MonitorStatus::Absent => row.absence.is_some(),
        MonitorStatus::Locked => row
            .session
            .as_ref()
            .is_some_and(|s| s.locked_by_violation || s.requires_token_reentry),
        MonitorStatus::InProgress => row
            .session
            .as_ref()
            .is_some_and(|s| s.status == ExamSessionStatus::InProgress),
        MonitorStatus::Submitted => row
            .session
            .as_ref()
            .is_some_and(|s| s.status != ExamSessionStatus::InProgress),
    }
}

pub(crate) fn matches_search(search: Option<&str>, entry: Option<&StudentDirectoryEntry>) -> bool {
    let Some(needle) = search.map(str::trim).filter(|s| !s.is_empty()) else {
        return true;
    };
    let lower = needle.to_lowercase();
    let Some(student) = entry else {
        return false;
    };
    student
        .name
        .as_deref()
        .is_some_and(|n| n.to_lowercase().contains(&lower))
        || student.nis.to_lowercase().contains(&lower)
}
