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
    pub is_public: Option<bool>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Copy, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolHolidaysQuery {
    pub from_date: Date,
    pub to_date: Date,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BulkDeleteAcademicCalendarsRequest {
    pub ids: Vec<Uuid>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SetAcademicCalendarsPublicRequest {
    pub ids: Vec<Uuid>,
    pub is_public: bool,
}
