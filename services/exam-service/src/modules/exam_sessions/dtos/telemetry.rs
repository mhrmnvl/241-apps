use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::exam_sessions::domain::{
    CallSuspensionReason, ExamSessionEvent, ExamSessionStatus, SessionEventType,
};
use crate::modules::seb::SebProof;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecordViolationsRequest {
    #[schema(minimum = 0, maximum = 1000)]
    pub count: i32,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ViolationCountDto {
    pub violation_count: i32,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SessionEventItemRequest {
    #[schema(min_length = 1, max_length = 64)]
    pub client_id: String,
    #[serde(rename = "type")]
    pub event_type: SessionEventType,
    pub is_violation: bool,
    #[serde(default)]
    #[schema(max_length = 200)]
    pub detail: Option<String>,
    pub occurred_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecordSessionEventsRequest {
    #[schema(max_items = 200)]
    pub events: Vec<SessionEventItemRequest>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SessionEventDto {
    pub id: Uuid,
    pub client_id: String,
    #[serde(rename = "type")]
    pub event_type: SessionEventType,
    pub is_violation: bool,
    pub detail: Option<String>,
    pub occurred_at: DateTime<Utc>,
}

impl From<ExamSessionEvent> for SessionEventDto {
    fn from(event: ExamSessionEvent) -> Self {
        Self {
            id: event.id,
            client_id: event.client_id,
            event_type: event.event_type,
            is_violation: event.is_violation,
            detail: event.detail,
            occurred_at: event.occurred_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RecordSessionEventsResponseDto {
    pub events: Vec<SessionEventDto>,
    pub violation_count: i32,
    pub requires_token_reentry: bool,
    pub locked_by_violation: bool,
    pub server_time: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SessionHeartbeatDto {
    pub locked_by_violation: bool,
    pub requires_token_reentry: bool,
    pub absent_since: Option<DateTime<Utc>>,
    pub deadline: DateTime<Utc>,
    pub server_time: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SessionSuspensionRequest {
    pub reason: CallSuspensionReason,
    #[schema(minimum = 1, maximum = 900)]
    pub seconds: i32,
    pub client_id: Uuid,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SessionSuspensionDto {
    pub deadline: DateTime<Utc>,
    pub finalize_at: DateTime<Utc>,
    pub extra_minutes: i32,
    pub suspended_seconds: i32,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ResumeSessionRequest {
    #[schema(min_length = 4, max_length = 12)]
    pub access_code: String,
    #[schema(min_length = 1, max_length = 100)]
    pub device_id: String,
    #[serde(default)]
    pub seb: Option<SebProof>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ResumeSessionResponseDto {
    pub session_id: Uuid,
    pub status: ExamSessionStatus,
    pub deadline: DateTime<Utc>,
    pub server_time: DateTime<Utc>,
    pub requires_token_reentry: bool,
}
