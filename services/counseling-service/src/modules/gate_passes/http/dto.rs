use chrono::NaiveDate;
use platform_core::pagination::SortOrder;
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::modules::gate_passes::domain::{GatePassDirection, GatePassSortBy, GatePassStatus};

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListGatePassesQuery {
    pub student_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub pass_date: Option<NaiveDate>,
    pub date_from: Option<NaiveDate>,
    pub date_to: Option<NaiveDate>,
    pub direction: Option<GatePassDirection>,
    pub status: Option<GatePassStatus>,
    pub search: Option<String>,
    pub sort_by: Option<GatePassSortBy>,
    pub sort_order: Option<SortOrder>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}
