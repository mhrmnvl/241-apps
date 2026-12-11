use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::exam_rooms::domain::ExamSessionStatus;
use crate::modules::exam_rooms::domain::monitor::MonitorStatus;
use crate::modules::exam_schedules::MakeupReason;

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub struct RoomMonitorQuery {
    #[param(minimum = 1)]
    pub page: Option<i64>,
    #[param(minimum = 5, maximum = 100)]
    pub limit: Option<i64>,
    pub search: Option<String>,
    pub status: Option<MonitorStatus>,
    #[param(rename = "classroomId")]
    pub classroom_id: Option<Uuid>,
    #[param(rename = "slotId")]
    pub slot_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RoomMonitorLastEventDto {
    #[serde(rename = "type")]
    pub event_type: String,
    pub occurred_at: DateTime<Utc>,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RoomMonitorSessionDto {
    pub session_id: Uuid,
    pub status: ExamSessionStatus,
    pub started_at: DateTime<Utc>,
    pub deadline: DateTime<Utc>,
    pub schedule_ends_at: DateTime<Utc>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub extra_minutes: i32,
    pub answered_count: i32,
    pub synced_answer_count: i32,
    pub unsynced_count: i32,
    pub last_seen_at: Option<DateTime<Utc>>,
    pub battery_level: Option<i32>,
    pub is_charging: Option<bool>,
    pub dnd_granted: Option<bool>,
    pub lock_task_active: Option<bool>,
    pub battery_unrestricted: Option<bool>,
    pub kiosk_mode: String,
    pub client: String,
    pub violation_count: i32,
    pub locked_by_violation: bool,
    pub requires_token_reentry: bool,
    pub last_event: Option<RoomMonitorLastEventDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RoomMonitorAbsenceDto {
    pub reason: MakeupReason,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RoomMonitorParticipantDto {
    pub seat_number: i32,
    pub student_id: Uuid,
    pub participant_number: Option<String>,
    pub student_name: Option<String>,
    pub nis: Option<String>,
    pub classroom_name: Option<String>,
    pub subject_name: Option<String>,
    pub package_title: String,
    pub schedule_id: String,
    pub total_questions: i32,
    pub offline: bool,
    pub session: Option<RoomMonitorSessionDto>,
    pub absence: Option<RoomMonitorAbsenceDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RoomMonitorRoomDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub capacity: i32,
    pub technician_name: Option<String>,
    pub current_supervisor_name: Option<String>,
    pub scheduled_supervisor_name: Option<String>,
    pub is_substituted: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RoomMonitorTokenDto {
    pub access_code: String,
    pub expires_at: DateTime<Utc>,
    pub rotation: i32,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RoomMonitorSummaryDto {
    pub total_registered: i64,
    pub not_started_count: i64,
    pub in_progress_count: i64,
    pub offline_or_unsynced_count: i64,
    pub locked_or_violation_count: i64,
    pub finished_count: i64,
    pub absent_marked_count: i64,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RoomMonitorWindowDto {
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RoomMonitorMetaDto {
    pub page: i64,
    pub limit: i64,
    pub total: i64,
    pub server_time: DateTime<Utc>,
    pub room: RoomMonitorRoomDto,
    pub token: Option<RoomMonitorTokenDto>,
    pub window: Option<RoomMonitorWindowDto>,
    pub summary: RoomMonitorSummaryDto,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RoomMonitorResponseDto {
    pub status_code: u16,
    pub message: String,
    pub data: Vec<RoomMonitorParticipantDto>,
    pub meta: RoomMonitorMetaDto,
}

impl RoomMonitorResponseDto {
    pub fn ok(data: Vec<RoomMonitorParticipantDto>, meta: RoomMonitorMetaDto) -> Self {
        Self {
            status_code: StatusCode::OK.as_u16(),
            message: "Success".to_owned(),
            data,
            meta,
        }
    }
}

impl IntoResponse for RoomMonitorResponseDto {
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(self)).into_response()
    }
}
