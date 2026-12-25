use std::collections::{HashMap, HashSet};

use jiff::Timestamp;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::exam_rooms::domain::monitor::ExamRoomActivityRef;
use crate::modules::exam_rooms::domain::report_rules::report_locked_error;
use crate::modules::exam_rooms::domain::reports::{ExamRoomReport, RoomReportStatus};
use crate::modules::exam_rooms::domain::{ExamRoom, ExamRoomSupervisor};
use crate::modules::exam_rooms::dtos::RoomReportSummaryDto;
use crate::modules::exam_rooms::repo;
use crate::modules::exam_schedules::{ExamLifecycle, ExamSchedule};

use super::RoomAccessService;

pub(crate) struct SlotRow {
    pub(crate) summary: RoomReportSummaryDto,
    pub(crate) classroom_ids: HashSet<Uuid>,
    pub(crate) grade_ids: HashSet<Uuid>,
    pub(crate) actual_user_id: Option<Uuid>,
    pub(crate) event_id: Uuid,
}

pub(crate) fn slot_summary_row(
    room: &ExamRoom,
    slot: &ExamRoomSupervisor,
    reg_count: i64,
    report: Option<&ExamRoomReport>,
    classroom_ids: HashSet<Uuid>,
    grade_ids: HashSet<Uuid>,
) -> SlotRow {
    SlotRow {
        summary: RoomReportSummaryDto {
            room_id: room.id,
            room_code: room.code.clone(),
            room_name: room.name.clone(),
            slot_id: slot.id,
            starts_at: slot.starts_at,
            ends_at: slot.ends_at,
            lifecycle: ExamLifecycle::at(Timestamp::now(), slot.starts_at, slot.ends_at),
            status: report.map_or(RoomReportStatus::Draft, |r| r.status),
            registered_count: reg_count,
            report_id: report.map(|r| r.id),
            has_attachment: report.is_some_and(|r| r.attachment.is_some()),
            attachment_name: report
                .and_then(|r| r.attachment.as_ref().map(|a| a.original_name.clone())),
            subject_names: Vec::new(),
            supervisor_name: None,
        },
        classroom_ids,
        grade_ids,
        actual_user_id: slot.actual_user_id,
        event_id: room.event_id,
    }
}

pub(crate) fn subject_names_for_row(
    row: &SlotRow,
    schedules: &[ExamSchedule],
    activities: &[ExamRoomActivityRef],
    subject_map: &HashMap<Uuid, String>,
) -> Vec<String> {
    let (start, end) = (row.summary.starts_at, row.summary.ends_at);
    let mut matching: Vec<&ExamSchedule> = schedules
        .iter()
        .filter(|s| {
            row.classroom_ids.contains(&s.classroom_id) && s.starts_at >= start && s.starts_at < end
        })
        .collect();
    matching.sort_by(|a, b| a.starts_at.cmp(&b.starts_at).then_with(|| a.id.cmp(&b.id)));
    let (mut seen, mut out) = (HashSet::new(), Vec::new());
    for sid in matching.into_iter().filter_map(|s| s.subject_id).chain(
        activities
            .iter()
            .filter(|a| {
                row.grade_ids.contains(&a.grade_id) && a.starts_at < end && a.ends_at > start
            })
            .map(|a| a.subject_id),
    ) {
        if let Some(name) = subject_map.get(&sid)
            && seen.insert(name.clone())
        {
            out.push(name.clone());
        }
    }
    out
}

pub(crate) struct ReportContext {
    pub(crate) room: ExamRoom,
    pub(crate) slot: ExamRoomSupervisor,
    pub(crate) report: ExamRoomReport,
}

pub(crate) fn group_by<T, F>(items: Vec<T>, key_fn: F) -> std::collections::HashMap<Uuid, Vec<T>>
where
    F: Fn(&T) -> Uuid,
{
    let mut map: std::collections::HashMap<Uuid, Vec<T>> = std::collections::HashMap::new();
    for item in items {
        map.entry(key_fn(&item)).or_default().push(item);
    }
    map
}

pub(crate) fn report_audit_reason(slot: &ExamRoomSupervisor) -> String {
    format!("Berita acara {} - {}", slot.starts_at, slot.ends_at)
}

pub(crate) async fn load_slot(
    pool: &PgPool,
    room_id: Uuid,
    slot_id: Uuid,
) -> Result<ExamRoomSupervisor, AppError> {
    repo::supervisor_queries::find_supervisor_by_id(pool, slot_id)
        .await?
        .filter(|s| s.room_id == room_id)
        .ok_or_else(|| AppError::not_found("SUPERVISION_SLOT_NOT_FOUND"))
}

pub(crate) async fn load_report_context(
    pool: &PgPool,
    user: &AuthenticatedUser,
    room_id: Uuid,
    slot_id: Uuid,
) -> Result<ReportContext, AppError> {
    let slot = load_slot(pool, room_id, slot_id).await?;
    let room = RoomAccessService::new(pool)
        .assert_can_view_slot(user, room_id, &slot)
        .await?;
    let report = repo::reports::ensure_report(pool, room_id, slot_id).await?;
    Ok(ReportContext { room, slot, report })
}

pub(crate) async fn load_editable_context(
    pool: &PgPool,
    user: &AuthenticatedUser,
    room_id: Uuid,
    slot_id: Uuid,
    now: Timestamp,
) -> Result<ReportContext, AppError> {
    let slot = load_slot(pool, room_id, slot_id).await?;
    let room = RoomAccessService::new(pool)
        .assert_can_write_slot(user, room_id, &slot, now)
        .await?;
    let report = repo::reports::ensure_report(pool, room_id, slot_id).await?;
    if report.status != RoomReportStatus::Draft {
        return Err(report_locked_error());
    }
    Ok(ReportContext { room, slot, report })
}
