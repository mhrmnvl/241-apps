use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use super::super::domain::{ExportEmployeesFilter, ListEmployeesFilter};

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListEmployeesQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub search: Option<String>,
    pub employment_type_id: Option<Uuid>,
    pub academic_year_id: Option<Uuid>,
    pub position_category_id: Option<Uuid>,
    pub is_active: Option<bool>,
}

impl From<ListEmployeesQuery> for ListEmployeesFilter {
    fn from(query: ListEmployeesQuery) -> Self {
        Self {
            search: query.search,
            employment_type_id: query.employment_type_id,
            academic_year_id: query.academic_year_id,
            position_category_id: query.position_category_id,
            is_active: query.is_active,
        }
    }
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExportEmployeesQuery {
    pub search: Option<String>,
    pub employment_type_id: Option<Uuid>,
    pub is_active: Option<bool>,
}

impl From<ExportEmployeesQuery> for ExportEmployeesFilter {
    fn from(query: ExportEmployeesQuery) -> Self {
        Self {
            search: query.search,
            employment_type_id: query.employment_type_id,
            is_active: query.is_active,
        }
    }
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ToggleActiveQuery {
    pub is_active: bool,
}
