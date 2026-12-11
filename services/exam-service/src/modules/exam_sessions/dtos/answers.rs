use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::exam_sessions::domain::ExamSessionStatus;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SaveAnswerRequest {
    pub question_id: Uuid,
    #[schema(min_length = 1, max_length = 64)]
    pub client_id: String,
    pub answer: Value,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SavedAnswerAckDto {
    pub question_id: Uuid,
    pub client_id: String,
    pub received_after_deadline: bool,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SaveAnswerItemRequest {
    pub question_id: Uuid,
    #[schema(min_length = 1, max_length = 64)]
    pub client_id: String,
    pub answer: Value,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SaveAnswersBatchRequest {
    #[schema(max_items = 250)]
    pub answers: Vec<SaveAnswerItemRequest>,
    #[serde(default)]
    #[schema(minimum = 0, maximum = 100)]
    pub battery_level: Option<i32>,
    #[serde(default)]
    pub is_charging: Option<bool>,
    #[serde(default)]
    pub dnd_granted: Option<bool>,
    #[serde(default)]
    pub lock_task_active: Option<bool>,
    #[serde(default)]
    pub battery_unrestricted: Option<bool>,
    #[serde(default)]
    #[schema(minimum = 0)]
    pub pending_local_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmedAnswerDto {
    pub question_id: Uuid,
    pub client_id: String,
    pub updated_at: DateTime<Utc>,
    pub received_after_deadline: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SkippedAnswerItemDto {
    pub question_id: Uuid,
    pub client_id: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SaveAnswersBatchResponseDto {
    pub confirmed: Vec<ConfirmedAnswerDto>,
    pub skipped: Vec<SkippedAnswerItemDto>,
    pub confirmed_count: i64,
    pub server_time: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SubmitSessionRequest {
    #[serde(default)]
    #[schema(minimum = 0, maximum = 1000)]
    pub violations: Option<i32>,
    #[serde(default)]
    #[schema(minimum = 0)]
    pub expected_answer_count: Option<i64>,
    #[serde(default)]
    #[schema(max_items = 250)]
    pub pending_answers: Option<Vec<SaveAnswerItemRequest>>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SubmitSessionResponseDto {
    pub status: ExamSessionStatus,
    pub submitted_at: Option<DateTime<Utc>>,
    pub confirmed_answer_count: i64,
    pub answers_stored: bool,
    pub server_time: DateTime<Utc>,
}
