use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::types::{AssessmentType, PredicateLetter, PrintSchoolHeader};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FinalScoreItemDto {
    pub name: String,
    #[serde(rename = "type")]
    pub assessment_type: AssessmentType,
    pub score: f64,
    pub max_score: f64,
    pub weight: f64,
    pub adjusted: bool,
    pub original_score: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FinalScoreStudentDto {
    pub enrollment_id: Uuid,
    pub student_name: Option<String>,
    pub student_nis: Option<String>,
    pub student_nisn: Option<String>,
    pub daily: Option<f64>,
    pub assignment: Option<f64>,
    pub practical: Option<f64>,
    pub midterm: Option<f64>,
    #[serde(rename = "final")]
    pub final_score: Option<f64>,
    pub score: Option<f64>,
    pub predicate: Option<PredicateLetter>,
    pub is_complete: Option<bool>,
    pub manual_score: Option<f64>,
    pub calculated_score: Option<f64>,
    pub type_weights: BTreeMap<String, f64>,
    pub missing_types: Vec<AssessmentType>,
    pub items: Vec<FinalScoreItemDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FinalScoreSubmissionDto {
    pub submitted_at: DateTime<Utc>,
    pub submitted_by_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FinalScoreSubjectDto {
    pub subject_id: Uuid,
    pub name: String,
    pub code: Option<String>,
    pub passing_score: i32,
    pub can_edit_manual: bool,
    pub submission: Option<FinalScoreSubmissionDto>,
    pub has_unsent_changes: bool,
    pub students: Vec<FinalScoreStudentDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassFinalScoresDto {
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub class_name: String,
    pub semester_name: String,
    pub academic_year_name: String,
    pub school: PrintSchoolHeader,
    pub subjects: Vec<FinalScoreSubjectDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SubjectFinalScorePrintDto {
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub class_name: String,
    pub semester_name: String,
    pub academic_year_name: String,
    pub school: PrintSchoolHeader,
    pub subject: FinalScoreSubjectDto,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ManualScoreInput {
    pub enrollment_id: Uuid,
    #[serde(default)]
    pub score: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SaveManualScoresRequest {
    pub scores: Vec<ManualScoreInput>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScoreSubmissionResultDto {
    pub submitted_at: DateTime<Utc>,
}
