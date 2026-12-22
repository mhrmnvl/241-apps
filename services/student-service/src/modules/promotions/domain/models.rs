use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::enrollments::domain::FullClass;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PromotionAction {
    Promote,
    Repeat,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GenerateRecommendationInput {
    pub source_academic_year_id: Uuid,
    pub target_academic_year_id: Uuid,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PromotionStudentInput {
    pub student_id: Uuid,
    pub source_classroom_id: Uuid,
    pub target_classroom_id: Uuid,
    pub action: PromotionAction,
    #[serde(default)]
    pub decline_reason: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PromotionInput {
    pub source_academic_year_id: Uuid,
    pub target_academic_year_id: Uuid,
    pub students: Vec<PromotionStudentInput>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PromotionRecommendationItemDto {
    pub student_id: Uuid,
    pub student_name: String,
    pub nis: String,
    pub source_classroom_id: Uuid,
    pub source_classroom_name: String,
    pub source_level: String,
    pub recommended_action: PromotionAction,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_classroom_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_classroom_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_level: Option<String>,
    pub average_score: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PromotionRecommendationDto {
    pub items: Vec<PromotionRecommendationItemDto>,
    pub total_students: usize,
    pub excluded_graduating_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PromotionPreviewItemDto {
    pub action: PromotionAction,
    pub student_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PromotionPreviewDto {
    pub items: Vec<PromotionPreviewItemDto>,
    pub total_students: usize,
    pub promoted_count: usize,
    pub repeated_count: usize,
    pub full_classes: Vec<PromotionFullClassDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PromotionFullClassDto {
    pub classroom_id: Uuid,
    pub classroom_name: String,
    pub capacity: i32,
    pub enrolled: i64,
    pub incoming: i64,
    pub missing_seats: i64,
}

impl From<FullClass> for PromotionFullClassDto {
    fn from(class: FullClass) -> Self {
        Self {
            classroom_id: class.classroom_id,
            classroom_name: class.code,
            capacity: class.capacity,
            enrolled: class.enrolled,
            incoming: class.incoming,
            missing_seats: class.missing,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PromotionResultDto {
    pub promoted: usize,
    pub repeated: usize,
    pub skipped: usize,
}

#[derive(Debug, Clone)]
pub struct PromotableEnrollment {
    pub student_id: Uuid,
    pub student_name: String,
    pub nis: String,
    pub source_classroom_id: Uuid,
    pub source_classroom_code: String,
    pub source_grade_level: i32,
    pub source_grade_name: String,
    pub average_score: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct TargetClassroom {
    pub id: Uuid,
    pub code: String,
    pub grade_level: i32,
    pub grade_name: String,
}
