use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use service_kit::gender::UserGender;
use service_kit::patch::PatchField;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::report_card_layout::SubjectPlacementDto;
use crate::shared::types::{AssessmentType, PredicateLetter, PrintSchoolHeader};
use crate::shared::unsent_scores::SubmissionStatus;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FinalScoreItemDto {
    pub name: String,
    #[serde(rename = "type")]
    pub assessment_type: AssessmentType,
    pub score: Option<f64>,
    pub max_score: f64,
    pub value: i32,
    pub adjusted: bool,
    pub original_score: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FinalScoreWeightsDto {
    pub summative: f64,
    pub sas: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FinalScoreStudentDto {
    pub enrollment_id: Uuid,
    pub student_name: Option<String>,
    pub student_nis: Option<String>,
    pub student_nisn: Option<String>,
    #[schema(value_type = Option<UserGender>)]
    pub student_gender: Option<String>,
    pub student_birth_place: Option<String>,
    #[schema(format = Date)]
    pub student_birth_date: Option<String>,
    pub summative: Option<i32>,
    pub sas: Option<i32>,
    pub score: Option<f64>,
    pub predicate: Option<PredicateLetter>,
    pub is_complete: Option<bool>,
    pub competency: Option<String>,
    pub manual_score: Option<f64>,
    pub calculated_score: Option<f64>,
    pub weights: FinalScoreWeightsDto,
    pub items: Vec<FinalScoreItemDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FinalScoreSubmissionDto {
    pub submitted_at: Timestamp,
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
    pub teaching_assignment_id: Option<Uuid>,
    pub teacher_name: Option<String>,
    pub submission: Option<FinalScoreSubmissionDto>,
    pub submission_status: SubmissionStatus,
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
    pub is_locked: bool,
    pub school: PrintSchoolHeader,
    pub subjects: Vec<FinalScoreSubjectDto>,
    pub subject_placements: Vec<SubjectPlacementDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SubjectFinalScorePrintDto {
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub class_name: String,
    pub semester_name: String,
    pub academic_year_name: String,
    pub is_locked: bool,
    pub school: PrintSchoolHeader,
    pub subject: FinalScoreSubjectDto,
}

#[derive(Debug, Clone, PartialEq, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ManualScoreInput {
    pub enrollment_id: Uuid,
    #[serde(default)]
    #[schema(value_type = Option<f64>)]
    pub score: PatchField<f64>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SaveManualScoresRequest {
    pub scores: Vec<ManualScoreInput>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScoreSubmissionResultDto {
    pub submitted_at: Timestamp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomLockResultDto {
    pub locked: bool,
    pub published: usize,
    pub already_published: usize,
    pub without_scores: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomUnlockResultDto {
    pub locked: bool,
    pub unpublished: i64,
}
