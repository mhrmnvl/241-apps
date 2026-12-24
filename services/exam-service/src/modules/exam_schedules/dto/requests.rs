use jiff::Timestamp;
use serde::{Deserialize, Deserializer};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::exam_schedules::domain::{ExamScheduleStatus, MakeupReason};
use crate::shared::policy::{ExamCategory, ExamType};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum EventPatch {
    #[default]
    Keep,
    Set(Option<Uuid>),
}

fn deserialize_event_patch<'de, D>(deserializer: D) -> Result<EventPatch, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<Uuid>::deserialize(deserializer).map(EventPatch::Set)
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub struct ExamScheduleQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    #[param(rename = "classroomId")]
    pub classroom_id: Option<Uuid>,
    #[param(rename = "packageId")]
    pub package_id: Option<Uuid>,
    pub status: Option<ExamScheduleStatus>,
    #[param(rename = "dateFrom")]
    pub date_from: Option<Timestamp>,
    #[param(rename = "dateTo")]
    pub date_to: Option<Timestamp>,
    pub category: Option<ExamCategory>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateExamScheduleRequest {
    pub package_id: Uuid,
    pub classroom_id: Uuid,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    #[schema(minimum = 1, maximum = 1440)]
    pub duration_minutes: i32,
    #[serde(default)]
    #[schema(minimum = 0, maximum = 1440)]
    pub min_submit_minutes: Option<i32>,
    #[serde(rename = "type")]
    pub exam_type: ExamType,
    #[serde(default)]
    pub event_id: Option<Uuid>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateExamScheduleRequest {
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    #[schema(minimum = 1, maximum = 1440)]
    pub duration_minutes: i32,
    #[serde(default)]
    #[schema(minimum = 0, maximum = 1440)]
    pub min_submit_minutes: Option<i32>,
    #[serde(rename = "type")]
    pub exam_type: ExamType,
    #[serde(default, deserialize_with = "deserialize_event_patch")]
    #[schema(value_type = Option<Uuid>, nullable = true)]
    pub event_id: EventPatch,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MakeupParticipantRequest {
    pub student_id: Uuid,
    pub reason: MakeupReason,
    #[serde(default)]
    #[schema(max_length = 200)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateMakeupRequest {
    #[serde(default)]
    pub package_id: Option<Uuid>,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    #[schema(minimum = 1, maximum = 1440)]
    pub duration_minutes: i32,
    #[schema(max_items = 100)]
    pub participants: Vec<MakeupParticipantRequest>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AddParticipantsRequest {
    #[schema(max_items = 100)]
    pub participants: Vec<MakeupParticipantRequest>,
}
