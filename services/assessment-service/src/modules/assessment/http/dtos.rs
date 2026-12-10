use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::shared::types::AssessmentType;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateAssessmentItemRequest {
    pub teaching_assignment_id: Uuid,
    pub name: String,
    #[serde(rename = "type")]
    pub assessment_type: AssessmentType,
    pub weight: Option<f64>,
    pub max_score: Option<f64>,
    pub material: Option<String>,
    pub kktp: Option<i32>,
    #[schema(value_type = Option<String>, format = Date)]
    pub assessment_date: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateAssessmentItemRequest {
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub assessment_type: Option<AssessmentType>,
    pub weight: Option<f64>,
    pub max_score: Option<f64>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub material: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<i32>)]
    pub kktp: PatchField<i32>,
    #[serde(default)]
    #[schema(value_type = Option<String>, format = Date)]
    pub assessment_date: PatchField<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssessmentWeightsQuery {
    pub teaching_assignment_id: Uuid,
}

#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssessmentWeightRecordRequest {
    #[serde(rename = "type")]
    pub assessment_type: AssessmentType,
    pub weight: f64,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReplaceAssessmentWeightsRequest {
    pub teaching_assignment_id: Uuid,
    pub weights: Vec<AssessmentWeightRecordRequest>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentScoreQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub enrollment_id: Option<Uuid>,
    pub assessment_item_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub student_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentScoreRosterQuery {
    pub assessment_item_id: Uuid,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateStudentScoreRequest {
    pub enrollment_id: Uuid,
    pub assessment_item_id: Uuid,
    pub score: Option<f64>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateStudentScoreRequest {
    #[serde(default)]
    #[schema(value_type = Option<f64>)]
    pub score: PatchField<f64>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub note: PatchField<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BulkStudentScoreRecordRequest {
    pub enrollment_id: Uuid,
    #[serde(default)]
    pub score: Option<f64>,
    #[serde(default)]
    #[schema(value_type = Option<f64>)]
    pub adjusted_score: PatchField<f64>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub note: PatchField<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BulkUpsertStudentScoreRequest {
    pub assessment_item_id: Uuid,
    pub records: Vec<BulkStudentScoreRecordRequest>,
}

#[derive(Debug, Clone, Copy, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExamItemImportTitlesQuery {
    pub teaching_assignment_id: Uuid,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExamItemImportRequest {
    pub teaching_assignment_id: Uuid,
    pub exam_title: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[expect(dead_code, reason = "OpenAPI schema enum for examType")]
pub(crate) enum ExamAdjustmentType {
    Midterm,
    Final,
}

#[derive(Debug, Clone, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExamScoreAdjustmentScopeQuery {
    pub classroom_id: Uuid,
    pub subject_id: Uuid,
    pub semester_id: Uuid,
    pub exam_title: String,
    pub event_name: Option<String>,
    #[param(value_type = Option<ExamAdjustmentType>)]
    pub exam_type: Option<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExamScoreAdjustmentInputRequest {
    pub student_id: Uuid,
    pub adjusted_score: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SaveExamScoreAdjustmentsRequest {
    pub classroom_id: Uuid,
    pub subject_id: Uuid,
    pub semester_id: Uuid,
    pub exam_title: String,
    pub event_name: Option<String>,
    #[schema(value_type = Option<ExamAdjustmentType>)]
    pub exam_type: Option<String>,
    pub scores: Vec<ExamScoreAdjustmentInputRequest>,
}
