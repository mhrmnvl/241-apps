use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::shared::day::Day;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListSchedulesQuery {
    pub teaching_assignment_id: Option<Uuid>,
    pub day: Option<Day>,
    pub time_slot_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomSchedulesQuery {
    pub semester_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScheduleIdsRequest {
    pub ids: Vec<Uuid>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LessonsQuery {
    pub day: Day,
    pub classroom_id: Option<Uuid>,
    pub employee_id: Option<Uuid>,
}
