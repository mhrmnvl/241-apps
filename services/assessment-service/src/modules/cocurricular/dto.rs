use platform_core::gender::UserGender;
use std::collections::BTreeMap;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::shared::types::CocurricularLevel;
use crate::shared::unsent_scores::SubmissionStatus;

#[derive(Debug, Clone, Copy, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CocurricularSemesterQuery {
    pub semester_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CocurricularClassroomsQuery {
    pub semester_id: Option<Uuid>,
    pub mine_only: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CocurricularDimensionDto {
    pub group: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CocurricularClassroomDto {
    pub id: Uuid,
    pub code: String,
    pub grade_id: Option<Uuid>,
    pub grade_name: Option<String>,
    pub grade_level: Option<i32>,
    pub activity_count: i64,
    pub can_manage: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CocurricularActivityDto {
    pub id: Uuid,
    pub dimension: String,
    pub description: String,
    pub can_edit: bool,
    pub submitted_at: Option<Timestamp>,
    pub submission_status: SubmissionStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CocurricularStudentDto {
    pub enrollment_id: Uuid,
    pub student_name: Option<String>,
    pub student_nis: Option<String>,
    pub student_nisn: Option<String>,
    #[schema(value_type = Option<UserGender>)]
    pub student_gender: Option<String>,
    pub levels: BTreeMap<Uuid, CocurricularLevel>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CocurricularDetailDto {
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub can_manage: bool,
    pub is_locked: bool,
    pub activities: Vec<CocurricularActivityDto>,
    pub students: Vec<CocurricularStudentDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateCocurricularActivityRequest {
    pub dimension: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateCocurricularActivityRequest {
    #[serde(default)]
    pub dimension: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CocurricularLevelInput {
    pub enrollment_id: Uuid,
    #[serde(default)]
    pub level: Option<CocurricularLevel>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SaveCocurricularScoresRequest {
    pub scores: Vec<CocurricularLevelInput>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SetCocurricularTeachersRequest {
    pub employee_ids: Vec<Uuid>,
}
