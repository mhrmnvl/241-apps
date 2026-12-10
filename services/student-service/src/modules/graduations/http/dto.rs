use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListGraduationsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub academic_year_id: Option<Uuid>,
    pub search: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListGraduationHoldsQuery {
    pub academic_year_id: Option<Uuid>,
}
