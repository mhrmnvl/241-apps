pub mod advance;
pub mod enums;
pub mod rules;
pub mod validation;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::shared::policy::{ExamPolicy, ExamType};

pub use advance::{
    ActivitySessionCloser, AdvanceDecision, AdvanceResult, NoopActivitySessionCloser,
    decide_advance,
};
pub use enums::{
    ActivityStatus, ActivityTokenMode, AutoStatusReason, ExamDeliveryMode, ExamEventStatus,
    ExamOfflineKind, ReadinessKey,
};
pub use rules::{
    ActivityEventRef, ActivityRuleCheck, assert_activity_allowed, assert_event_type_change_allowed,
    assert_exam_event_type, assert_type_allowed, types_in_category,
};
pub use validation::{
    CreateValidationInput, MAX_DURATION_MINUTES, assert_can_attach_package,
    assert_package_status_ready, assert_status_transition_allowed, parse_jakarta_day_range,
    validate_create_activity,
};

pub const SYSTEM_ACTOR_ID: Uuid = Uuid::nil();

#[derive(Debug, Clone, PartialEq)]
pub struct ExamActivity {
    pub id: Uuid,
    pub semester_id: Uuid,
    pub event_id: Option<Uuid>,
    pub grade_id: Uuid,
    pub subject_id: Uuid,
    pub package_id: Option<Uuid>,
    pub exam_type: ExamType,
    pub token_mode: ActivityTokenMode,
    pub token_rotation: i32,
    pub preset_id: Option<Uuid>,
    pub policy: ExamPolicy,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub duration_minutes: i32,
    pub delivery_mode: ExamDeliveryMode,
    pub offline_kind: Option<ExamOfflineKind>,
    pub max_score: f64,
    pub auto_status: bool,
    pub status: ActivityStatus,
    pub created_by_id: Uuid,
}

#[derive(Debug, Clone)]
pub struct NewExamActivity {
    pub semester_id: Uuid,
    pub event_id: Option<Uuid>,
    pub grade_id: Uuid,
    pub subject_id: Uuid,
    pub package_id: Option<Uuid>,
    pub exam_type: ExamType,
    pub token_mode: ActivityTokenMode,
    pub preset_id: Option<Uuid>,
    pub policy: ExamPolicy,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub duration_minutes: i32,
    pub delivery_mode: ExamDeliveryMode,
    pub offline_kind: Option<ExamOfflineKind>,
    pub max_score: f64,
    pub auto_status: bool,
    pub created_by_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityScheduleSummary {
    pub id: Uuid,
    pub classroom_id: Uuid,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityDetailSchedule {
    pub schedule_id: Uuid,
    pub classroom_id: Uuid,
    pub classroom_name: Option<String>,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ActivityDetail {
    pub activity: ExamActivity,
    pub schedules: Vec<ActivityDetailSchedule>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NamedActivity {
    pub activity: ExamActivity,
    pub subject_name: Option<String>,
    pub grade_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyPresetRecord {
    pub id: Uuid,
    pub exam_type: ExamType,
    pub policy: ExamPolicy,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadinessCheck {
    pub key: ReadinessKey,
    pub ok: bool,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityReadiness {
    pub activity_id: Uuid,
    pub subject_name: Option<String>,
    pub grade_name: Option<String>,
    pub starts_at: DateTime<Utc>,
    pub delivery_mode: ExamDeliveryMode,
    pub checks: Vec<ReadinessCheck>,
}
