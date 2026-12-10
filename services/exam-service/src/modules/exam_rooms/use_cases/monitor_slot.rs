use chrono::{DateTime, Utc};
use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_activities::ExamDeliveryMode;
use crate::modules::exam_rooms::domain::attendance_scope::local_day_range;
use crate::modules::exam_rooms::domain::reports::ExamRoomReportAbsence;
use crate::modules::exam_rooms::domain::{ExamRoom, ExamRoomSupervisor};
use crate::modules::exam_rooms::repo;
use crate::modules::exam_schedules::{ExamSchedule, list_schedules_for_event_window};
use crate::shared::teacher_scope::has_permission;
use crate::state::ExamState;

use super::{PERM_MANAGE_ALL, PERM_READ_ALL, PERM_TECHNICIAN, RoomAccessService};

pub(crate) async fn resolve_slot(
    state: &ExamState,
    user: &AuthenticatedUser,
    room: &ExamRoom,
    slot_id: Option<Uuid>,
    now: DateTime<Utc>,
) -> Result<Option<ExamRoomSupervisor>, ExamError> {
    let access = RoomAccessService::new(&state.pool);
    if let Some(sid) = slot_id {
        let slot = repo::supervisor_queries::find_supervisor_by_id(&state.pool, sid)
            .await?
            .filter(|s| s.room_id == room.id)
            .ok_or_else(|| ExamError::not_found("Jadwal pengawasan tidak ditemukan"))?;
        access.assert_can_view_slot(user, room.id, &slot).await?;
        return Ok(Some(slot));
    }
    let current = repo::supervisor_queries::find_supervisor_at(&state.pool, room.id, now).await?;
    let uid = user.user_uuid()?;
    if has_permission(user, PERM_MANAGE_ALL)
        || has_permission(user, PERM_READ_ALL)
        || (has_permission(user, PERM_TECHNICIAN) && room.technician_user_id == Some(uid))
    {
        return Ok(current);
    }
    let own: Vec<ExamRoomSupervisor> = repo::supervisors::list_supervisors(&state.pool, room.id)
        .await?
        .into_iter()
        .filter(|s| s.actual_user_id == Some(uid) || s.scheduled_user_id == Some(uid))
        .collect();
    if own.is_empty() {
        return Err(ExamError::forbidden_code(
            "ROOM_FORBIDDEN",
            "Anda tidak berwenang pada ruangan ini",
        ));
    }
    if let Some(ref cur) = current
        && own.iter().any(|s| s.id == cur.id)
    {
        return Ok(current);
    }
    Ok(own
        .iter()
        .find(|s| s.starts_at > now)
        .or_else(|| own.last())
        .cloned())
}

pub(crate) async fn load_room_schedules(
    state: &ExamState,
    event_id: Uuid,
    slot: Option<&ExamRoomSupervisor>,
    now: DateTime<Utc>,
) -> Result<Vec<ExamSchedule>, ExamError> {
    let (from, to) = match slot {
        Some(s) => (s.starts_at, s.ends_at),
        None => local_day_range(now, state.tz),
    };
    let rows = list_schedules_for_event_window(&state.pool, event_id, from, to).await?;
    Ok(rows
        .into_iter()
        .filter(|r| r.delivery_mode == ExamDeliveryMode::Offline || r.package_id.is_some())
        .collect())
}

pub(crate) async fn load_slot_absences(
    state: &ExamState,
    room_id: Uuid,
    slot: Option<&ExamRoomSupervisor>,
) -> Result<Vec<ExamRoomReportAbsence>, ExamError> {
    let Some(s) = slot else {
        return Ok(Vec::new());
    };
    let Some(report) = repo::reports::find_report_by_slot(&state.pool, room_id, s.id).await? else {
        return Ok(Vec::new());
    };
    repo::report_absences::list_absences_by_report(&state.pool, report.id).await
}
