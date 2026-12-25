use jiff::Timestamp;
use platform_core::gender::UserGender;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::models_items::{AssessmentTeachingAssignmentRefDto, AssessmentUserRefDto};
use crate::shared::types::AssessmentType;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentScoreAssessmentItemDto {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub teaching_assignment: Option<AssessmentTeachingAssignmentRefDto>,
    pub id: Uuid,
    pub teaching_assignment_id: Uuid,
    pub name: String,
    #[serde(rename = "type")]
    pub assessment_type: AssessmentType,
    pub weight: f64,
    pub max_score: f64,
    pub material: Option<String>,
    pub kktp: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentScoreStudentRefDto {
    pub id: Uuid,
    pub user_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<AssessmentUserRefDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentScoreEnrollmentDto {
    pub id: Uuid,
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub student: Option<StudentScoreStudentRefDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentScoreDto {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assessment_item: Option<StudentScoreAssessmentItemDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enrollment: Option<StudentScoreEnrollmentDto>,
    pub id: Uuid,
    pub enrollment_id: Uuid,
    pub assessment_item_id: Uuid,
    pub score: Option<f64>,
    pub note: Option<String>,
    pub corrected_by_id: Option<Uuid>,
    pub corrected_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RosterAssessmentItemDto {
    pub id: Uuid,
    pub name: String,
    #[serde(rename = "type")]
    pub assessment_type: AssessmentType,
    pub weight: f64,
    pub max_score: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentScoreRosterItemDto {
    pub enrollment_id: Uuid,
    pub student_name: String,
    pub nis: String,
    pub nisn: String,
    #[schema(value_type = Option<UserGender>)]
    pub gender: Option<String>,
    pub score_id: Option<Uuid>,
    pub score: Option<f64>,
    pub adjusted_score: Option<f64>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentScoreRosterDto {
    pub assessment_item: RosterAssessmentItemDto,
    pub items: Vec<StudentScoreRosterItemDto>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentScoreBulkResultDto {
    pub saved: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExamItemImportTitlesDto {
    pub titles: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExamImportRowDto {
    pub enrollment_id: Uuid,
    pub student_name: Option<String>,
    pub score: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExamItemImportPreviewDto {
    pub exam_title: String,
    pub item_name: String,
    pub item_exists: bool,
    pub matched: Vec<ExamImportRowDto>,
    pub unmatched: Vec<ExamImportRowDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExamItemImportResultDto {
    pub assessment_item_id: Uuid,
    pub exam_title: String,
    pub applied: usize,
    pub unmatched: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExamScoreAdjustmentRowDto {
    pub enrollment_id: Uuid,
    pub student_id: Uuid,
    pub original_score: Option<f64>,
    pub adjusted_score: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExamScoreAdjustmentsDto {
    pub can_edit: bool,
    pub rows: Vec<ExamScoreAdjustmentRowDto>,
}
