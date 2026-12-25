use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::exam_rooms::domain::reports::RoomReportStatus;
use crate::modules::exam_schedules::ExamLifecycle;

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub struct RoomOverviewQuery {
    #[param(rename = "eventId")]
    pub event_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub struct RoomReportListQuery {
    #[param(rename = "eventId")]
    pub event_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RoomOverviewDto {
    pub id: Uuid,
    pub event_id: Uuid,
    pub code: String,
    pub name: String,
    pub building: Option<String>,
    pub capacity: i32,
    pub registered_count: i64,
    pub technician_name: Option<String>,
    pub current_supervisor_name: Option<String>,
    pub is_substituted: bool,
    pub is_active_now: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RoomFieldNoteDto {
    pub id: Uuid,
    pub room_id: Uuid,
    pub room_name: String,
    pub slot_id: Uuid,
    pub student_id: Uuid,
    pub student_name: Option<String>,
    pub session_id: Option<Uuid>,
    pub category: String,
    pub note: String,
    pub recorded_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RoomReportSummaryDto {
    pub room_id: Uuid,
    pub room_code: String,
    pub room_name: String,
    pub slot_id: Uuid,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub lifecycle: ExamLifecycle,
    pub status: RoomReportStatus,
    pub registered_count: i64,
    pub report_id: Option<Uuid>,
    pub has_attachment: bool,
    pub attachment_name: Option<String>,
    pub subject_names: Vec<String>,
    pub supervisor_name: Option<String>,
}
