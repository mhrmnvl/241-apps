use jiff::Timestamp;
use platform_core::error::Refusal;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::exam_activities::domain::{
    ActivityReadiness, ExamDeliveryMode, PolicyPresetRecord, ReadinessCheck, ReadinessKey,
};
use crate::shared::policy::{ExamCategory, ExamPolicy, ExamType, category_of};

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ActivityReadinessCheckDto {
    pub key: ReadinessKey,
    pub ok: bool,
    pub detail: Refusal,
}

impl From<ReadinessCheck> for ActivityReadinessCheckDto {
    fn from(row: ReadinessCheck) -> Self {
        Self {
            key: row.key,
            ok: row.ok,
            detail: row.detail,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ActivityReadinessDto {
    pub activity_id: Uuid,
    pub subject_name: Option<String>,
    pub grade_name: Option<String>,
    pub starts_at: Timestamp,
    pub delivery_mode: ExamDeliveryMode,
    pub checks: Vec<ActivityReadinessCheckDto>,
}

impl From<ActivityReadiness> for ActivityReadinessDto {
    fn from(row: ActivityReadiness) -> Self {
        Self {
            activity_id: row.activity_id,
            subject_name: row.subject_name,
            grade_name: row.grade_name,
            starts_at: row.starts_at,
            delivery_mode: row.delivery_mode,
            checks: row
                .checks
                .into_iter()
                .map(ActivityReadinessCheckDto::from)
                .collect(),
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct IssueParticipantNumbersResponseDto {
    pub issued: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExamPolicyPresetDto {
    #[serde(rename = "type")]
    pub exam_type: ExamType,
    pub category: ExamCategory,
    pub policy: ExamPolicy,
    pub updated_at: Timestamp,
}

impl From<PolicyPresetRecord> for ExamPolicyPresetDto {
    fn from(preset: PolicyPresetRecord) -> Self {
        Self {
            exam_type: preset.exam_type,
            category: category_of(preset.exam_type),
            policy: preset.policy,
            updated_at: preset.updated_at,
        }
    }
}
