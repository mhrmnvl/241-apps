use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::types::AssessmentType;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssessmentSubjectRefDto {
    pub id: Uuid,
    pub code: Option<String>,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssessmentClassroomRefDto {
    pub id: Uuid,
    pub code: String,
    pub name: Option<String>,
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssessmentUserProfileRefDto {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssessmentUserRefDto {
    pub id: Uuid,
    pub identifier: String,
    pub is_active: bool,
    pub profile: Option<AssessmentUserProfileRefDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssessmentEmployeeRefDto {
    pub id: Uuid,
    pub user_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<AssessmentUserRefDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssessmentTeachingAssignmentRefDto {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub classroom_id: Uuid,
    pub subject_id: Uuid,
    pub semester_id: Uuid,
    pub passing_score: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<AssessmentSubjectRefDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub classroom: Option<AssessmentClassroomRefDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employee: Option<AssessmentEmployeeRefDto>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssessmentItemCountDto {
    pub student_scores: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssessmentItemDto {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub teaching_assignment: Option<AssessmentTeachingAssignmentRefDto>,
    #[serde(rename = "_count", skip_serializing_if = "Option::is_none")]
    pub count: Option<AssessmentItemCountDto>,
    pub id: Uuid,
    pub teaching_assignment_id: Uuid,
    pub name: String,
    #[serde(rename = "type")]
    pub assessment_type: AssessmentType,
    pub weight: f64,
    pub max_score: f64,
    pub material: Option<String>,
    pub kktp: Option<i32>,
    pub assessment_date: Option<NaiveDate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graded_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub student_count: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssessmentWeightDto {
    #[serde(rename = "type")]
    pub assessment_type: AssessmentType,
    pub weight: f64,
}
