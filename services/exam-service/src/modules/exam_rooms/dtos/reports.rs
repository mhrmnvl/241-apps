use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::exam_activities::{ExamDeliveryMode, ExamOfflineKind};
use crate::modules::exam_rooms::domain::SessionAuditAction;
use crate::modules::exam_rooms::domain::reports::{RoomExecutionCondition, RoomReportStatus};
use crate::modules::exam_schedules::MakeupReason;

use super::{NullablePatch, deserialize_nullable_patch};

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateRoomReportRequest {
    #[serde(default)]
    pub condition: Option<RoomExecutionCondition>,
    #[serde(default, deserialize_with = "deserialize_nullable_patch")]
    #[schema(value_type = Option<String>, nullable = true, max_length = 2000)]
    pub incident_notes: NullablePatch<String>,
    #[serde(default)]
    pub reopen: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecordRoomAbsenceRequest {
    pub student_id: Uuid,
    pub schedule_id: Uuid,
    pub reason: MakeupReason,
    #[serde(default)]
    #[schema(max_length = 200, nullable = true)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecordRoomFieldNoteRequest {
    pub student_id: Uuid,
    #[serde(default)]
    pub session_id: Option<Uuid>,
    #[schema(min_length = 1, max_length = 50)]
    pub category: String,
    #[schema(min_length = 1, max_length = 300)]
    pub note: String,
}

#[derive(Debug, Clone, ToSchema)]
pub struct ReportFileUploadForm {
    #[schema(value_type = String, format = Binary)]
    pub file: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReportScheduleDto {
    pub schedule_id: Option<Uuid>,
    pub activity_id: Option<Uuid>,
    pub delivery_mode: ExamDeliveryMode,
    pub offline_kind: Option<ExamOfflineKind>,
    pub package_title: Option<String>,
    pub grade_id: Option<Uuid>,
    pub subject_name: Option<String>,
    pub classroom_name: Option<String>,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub registered_count: i64,
    pub started_count: Option<i64>,
    pub submitted_count: Option<i64>,
    pub absent_count: i64,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReportAbsenceDto {
    pub id: Uuid,
    pub student_id: Uuid,
    pub student_name: Option<String>,
    pub nis: Option<String>,
    pub schedule_id: Uuid,
    pub reason: MakeupReason,
    pub note: Option<String>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReportFieldNoteDto {
    pub id: Uuid,
    pub student_id: Uuid,
    pub student_name: Option<String>,
    pub session_id: Option<Uuid>,
    pub category: String,
    pub note: String,
    pub recorded_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReportAuditDto {
    pub id: Uuid,
    pub session_id: Option<Uuid>,
    pub action: SessionAuditAction,
    pub actor_id: Uuid,
    pub reason: String,
    pub metadata: Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RoomReportSlotDto {
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RoomReportDto {
    pub report_id: Uuid,
    pub room_id: Uuid,
    pub slot_id: Uuid,
    pub status: RoomReportStatus,
    pub condition: RoomExecutionCondition,
    pub incident_notes: Option<String>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub verified_at: Option<DateTime<Utc>>,
    pub has_attachment: bool,
    pub attachment_name: Option<String>,
    pub slot: RoomReportSlotDto,
    pub schedules: Vec<ReportScheduleDto>,
    pub absences: Vec<ReportAbsenceDto>,
    pub field_notes: Vec<ReportFieldNoteDto>,
    pub audit_logs: Vec<ReportAuditDto>,
}
