pub(crate) mod attendance_files;
pub(crate) mod directory;
pub(crate) mod events;
pub(crate) mod generate_seats;
pub(crate) mod monitor;
pub(crate) mod monitor_mapper;
pub(crate) mod monitor_roster;
pub(crate) mod monitor_slot;
pub(crate) mod overview;
pub(crate) mod participant_numbers;
pub(crate) mod print_pack;
pub(crate) mod recovery;
pub(crate) mod report_context;
pub(crate) mod report_entries;
pub(crate) mod report_files;
pub(crate) mod report_list;
pub(crate) mod report_schedules;
pub(crate) mod report_view;
pub(crate) mod report_write;
pub(crate) mod reset_credentials;
pub(crate) mod room_access;
pub(crate) mod room_seats;
pub(crate) mod room_tokens;
pub(crate) mod room_visibility;
pub(crate) mod rooms;
pub(crate) mod supervisors;

use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use platform_core::storage::delete_or_log;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::exam_rooms::domain::reports::ExamRoomReportAbsence;
use crate::modules::exam_rooms::domain::{
    ExamRoom, ExamRoomSeat, ExamSessionAuditLog, NewExamSessionAuditLog,
};
use crate::modules::exam_rooms::repo;
use crate::state::ExamState;

pub use room_access::{
    PERM_EVENTS_MANAGE, PERM_EVENTS_READ, PERM_MANAGE_ALL, PERM_READ_ALL, PERM_SUPERVISE,
    PERM_TECHNICIAN, RoomAccessService,
};
pub use room_visibility::visible_rooms;

pub async fn find_seat(
    pool: &PgPool,
    event_id: Uuid,
    student_id: Uuid,
) -> Result<Option<ExamRoomSeat>, AppError> {
    repo::seats::find_seat(pool, event_id, student_id).await
}

pub async fn find_room_by_id(pool: &PgPool, room_id: Uuid) -> Result<Option<ExamRoom>, AppError> {
    repo::rooms::find_room_by_id(pool, room_id).await
}

pub async fn write_session_audit_log(
    pool: &PgPool,
    input: &NewExamSessionAuditLog,
) -> Result<ExamSessionAuditLog, AppError> {
    repo::audit::write_audit_log(pool, input).await
}

pub async fn list_absences_by_schedule_student(
    pool: &PgPool,
    schedule_id: Uuid,
    student_id: Uuid,
) -> Result<Vec<ExamRoomReportAbsence>, AppError> {
    repo::report_absences::list_absences_by_schedule_student(pool, schedule_id, student_id).await
}

pub async fn list_absences_by_schedule_students(
    pool: &PgPool,
    schedule_id: Uuid,
    student_ids: &[Uuid],
) -> Result<Vec<ExamRoomReportAbsence>, AppError> {
    repo::report_absences::list_absences_by_schedule_students(pool, schedule_id, student_ids).await
}

async fn settle_upload<T>(
    state: &ExamState,
    new_key: &str,
    result: Result<(T, Option<String>), AppError>,
) -> Result<T, AppError> {
    let unused_key = match &result {
        Ok((_, previous_key)) => previous_key.as_deref().filter(|key| *key != new_key),
        Err(_) => Some(new_key),
    };
    if let Some(key) = unused_key {
        delete_or_log(state.storage.as_ref(), key, "unused exam room file").await;
    }
    result.map(|(saved, _)| saved)
}

pub(crate) async fn audit_mirror(
    state: &ExamState,
    actor_id: Uuid,
    action: &str,
    resource: &str,
    resource_id: Uuid,
    metadata: Value,
) {
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_id.to_string()),
            action: action.to_owned(),
            resource: resource.to_owned(),
            resource_id: Some(resource_id.to_string()),
            metadata: Some(metadata),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}
