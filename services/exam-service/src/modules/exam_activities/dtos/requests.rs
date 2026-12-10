use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::exam_activities::domain::{
    ActivityStatus, ActivityTokenMode, ExamDeliveryMode, ExamOfflineKind,
};
use crate::shared::policy::{ExamCategory, ExamType};

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub struct ExamActivityQuery {
    pub category: Option<ExamCategory>,
}

#[derive(Debug, Clone, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub struct ActivityReadinessQuery {
    #[param(rename = "eventId")]
    pub event_id: Option<Uuid>,
    pub date: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateActivityRequest {
    pub semester_id: Uuid,
    pub event_id: Option<Uuid>,
    pub grade_id: Uuid,
    pub subject_id: Uuid,
    pub package_id: Option<Uuid>,
    #[serde(rename = "type")]
    pub exam_type: ExamType,
    #[serde(default)]
    pub classroom_ids: Vec<Uuid>,
    pub preset_name: Option<ExamType>,
    pub token_mode: ActivityTokenMode,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    #[schema(minimum = 1, maximum = 1440)]
    pub duration_minutes: i32,
    pub delivery_mode: Option<ExamDeliveryMode>,
    pub offline_kind: Option<ExamOfflineKind>,
    #[schema(minimum = 1, maximum = 1000)]
    pub max_score: Option<f64>,
    pub auto_status: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AssignActivityClassroomsRequest {
    #[schema(min_items = 1)]
    pub classroom_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AttachActivityPackageRequest {
    pub package_id: Uuid,
    #[schema(min_items = 1)]
    pub classroom_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateActivityStatusRequest {
    pub status: ActivityStatus,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateActivityAutoStatusRequest {
    pub auto_status: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateActivityPolicyRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(minimum = 1, maximum = 10)]
    pub violation_limit: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(minimum = 3000, maximum = 60000)]
    pub focus_threshold_ms: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(minimum = 10_000, maximum = 120_000)]
    pub heartbeat_interval_ms: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(minimum = 30_000, maximum = 600_000)]
    pub gap_recorded_ms: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(minimum = 30_000, maximum = 3_600_000)]
    pub gap_token_ms: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(minimum = 1, maximum = 5)]
    pub gap_violation_from: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(minimum = 300, maximum = 3600)]
    pub token_slot_seconds: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(minimum = 0, maximum = 120)]
    pub late_tolerance_minutes: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(minimum = 0, maximum = 180)]
    pub min_submit_minutes: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(minimum = 0, maximum = 60)]
    pub auto_open_lead_minutes: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(minimum = 0, maximum = 240)]
    pub auto_close_grace_minutes: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shuffle_questions: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shuffle_choices: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_web: Option<bool>,
}
