use serde::Deserialize;
use serde_json::Value;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::exam_packages::domain::ExamPackageStatus;
use crate::modules::questions::{ItemResolution, QuestionType};

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub struct ExamPackageQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub subject_id: Option<Uuid>,
    pub grade_id: Option<Uuid>,
    pub status: Option<ExamPackageStatus>,
    pub search: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenameExamPackageRequest {
    pub title: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateExamPackageRequest {
    pub title: String,
    pub subject_id: Uuid,
    pub grade_id: Uuid,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AddPackageQuestionRequest {
    #[serde(default)]
    pub author_employee_id: Option<Uuid>,
    #[serde(rename = "type")]
    pub question_type: QuestionType,
    pub body_html: String,
    pub content: Value,
    pub points: f64,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePackageQuestionRequest {
    #[serde(default)]
    pub body_html: Option<String>,
    #[serde(default)]
    pub content: Option<Value>,
    #[serde(default)]
    pub points: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReorderPackageQuestionsRequest {
    pub question_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TakePackageQuestionsRequest {
    pub source_package_id: Uuid,
    pub question_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ApproveExamPackageRequest {
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PackageQuestionNoteRequest {
    pub question_id: Uuid,
    pub note: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReturnExamPackageRequest {
    pub note: String,
    pub question_notes: Vec<PackageQuestionNoteRequest>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AdjustPackageItemKeyRequest {
    pub resolution: ItemResolution,
    #[serde(default)]
    pub override_content: Option<Value>,
    pub reason: String,
}
