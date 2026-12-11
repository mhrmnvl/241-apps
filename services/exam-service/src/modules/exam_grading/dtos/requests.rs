use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::exam_sessions::ExamSessionStatus;
use crate::shared::policy::ExamCategory;

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
#[into_params(parameter_in = Query)]
pub struct GradingScheduleQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    #[param(rename = "semesterId")]
    pub semester_id: Option<Uuid>,
    pub category: Option<ExamCategory>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
#[into_params(parameter_in = Query)]
pub struct GradingSessionQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub status: Option<ExamSessionStatus>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GradeAnswerRequest {
    #[schema(minimum = 0)]
    pub score: f64,
    #[serde(default)]
    #[schema(max_length = 500)]
    pub note: Option<String>,
}
