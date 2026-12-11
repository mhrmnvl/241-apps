use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::exam_activities::domain::{
    ActivityDetail, ActivityDetailSchedule, ActivityStatus, ActivityTokenMode, ExamActivity,
    ExamDeliveryMode, ExamOfflineKind, NamedActivity,
};
use crate::shared::policy::{ExamCategory, ExamPolicy, ExamType, category_of};

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExamActivityDto {
    pub id: Uuid,
    pub semester_id: Uuid,
    pub event_id: Option<Uuid>,
    pub grade_id: Uuid,
    pub subject_id: Uuid,
    pub package_id: Option<Uuid>,
    pub delivery_mode: ExamDeliveryMode,
    pub offline_kind: Option<ExamOfflineKind>,
    pub max_score: f64,
    pub auto_status: bool,
    #[serde(rename = "type")]
    pub exam_type: ExamType,
    pub category: ExamCategory,
    pub token_mode: ActivityTokenMode,
    pub token_rotation: i32,
    pub policy: ExamPolicy,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub duration_minutes: i32,
    pub status: ActivityStatus,
    pub subject_name: Option<String>,
    pub grade_name: Option<String>,
}

impl ExamActivityDto {
    pub fn from_activity(
        activity: &ExamActivity,
        subject_name: Option<String>,
        grade_name: Option<String>,
    ) -> Self {
        Self {
            id: activity.id,
            semester_id: activity.semester_id,
            event_id: activity.event_id,
            grade_id: activity.grade_id,
            subject_id: activity.subject_id,
            package_id: activity.package_id,
            delivery_mode: activity.delivery_mode,
            offline_kind: activity.offline_kind,
            max_score: activity.max_score,
            auto_status: activity.auto_status,
            exam_type: activity.exam_type,
            category: category_of(activity.exam_type),
            token_mode: activity.token_mode,
            token_rotation: activity.token_rotation,
            policy: activity.policy,
            starts_at: activity.starts_at,
            ends_at: activity.ends_at,
            duration_minutes: activity.duration_minutes,
            status: activity.status,
            subject_name,
            grade_name,
        }
    }
}

impl From<ExamActivity> for ExamActivityDto {
    fn from(activity: ExamActivity) -> Self {
        Self::from_activity(&activity, None, None)
    }
}

impl From<NamedActivity> for ExamActivityDto {
    fn from(named: NamedActivity) -> Self {
        Self::from_activity(&named.activity, named.subject_name, named.grade_name)
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExamActivityScheduleDto {
    pub schedule_id: Uuid,
    pub classroom_id: Uuid,
    pub classroom_name: Option<String>,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
}

impl From<ActivityDetailSchedule> for ExamActivityScheduleDto {
    fn from(row: ActivityDetailSchedule) -> Self {
        Self {
            schedule_id: row.schedule_id,
            classroom_id: row.classroom_id,
            classroom_name: row.classroom_name,
            starts_at: row.starts_at,
            ends_at: row.ends_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExamActivityDetailDto {
    pub id: Uuid,
    pub semester_id: Uuid,
    pub event_id: Option<Uuid>,
    pub grade_id: Uuid,
    pub subject_id: Uuid,
    pub package_id: Option<Uuid>,
    pub delivery_mode: ExamDeliveryMode,
    pub offline_kind: Option<ExamOfflineKind>,
    pub max_score: f64,
    pub auto_status: bool,
    #[serde(rename = "type")]
    pub exam_type: ExamType,
    pub category: ExamCategory,
    pub token_mode: ActivityTokenMode,
    pub token_rotation: i32,
    pub policy: ExamPolicy,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub duration_minutes: i32,
    pub status: ActivityStatus,
    pub subject_name: Option<String>,
    pub grade_name: Option<String>,
    pub schedules: Vec<ExamActivityScheduleDto>,
}

impl From<ActivityDetail> for ExamActivityDetailDto {
    fn from(detail: ActivityDetail) -> Self {
        let dto = ExamActivityDto::from(detail.activity);
        Self {
            id: dto.id,
            semester_id: dto.semester_id,
            event_id: dto.event_id,
            grade_id: dto.grade_id,
            subject_id: dto.subject_id,
            package_id: dto.package_id,
            delivery_mode: dto.delivery_mode,
            offline_kind: dto.offline_kind,
            max_score: dto.max_score,
            auto_status: dto.auto_status,
            exam_type: dto.exam_type,
            category: dto.category,
            token_mode: dto.token_mode,
            token_rotation: dto.token_rotation,
            policy: dto.policy,
            starts_at: dto.starts_at,
            ends_at: dto.ends_at,
            duration_minutes: dto.duration_minutes,
            status: dto.status,
            subject_name: dto.subject_name,
            grade_name: dto.grade_name,
            schedules: detail
                .schedules
                .into_iter()
                .map(ExamActivityScheduleDto::from)
                .collect(),
        }
    }
}
