use jiff::civil::Date;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListAcademicCalendarsQuery {
    pub academic_year_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub type_id: Option<Uuid>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Copy, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolHolidaysQuery {
    pub date_from: Date,
    pub date_to: Date,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BulkDeleteAcademicCalendarsRequest {
    pub ids: Vec<Uuid>,
}
