use platform_core::pagination::SortOrder;
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::modules::cases::domain::{CaseCategory, CaseSortBy, CaseStatus};

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListCasesQuery {
    pub student_id: Option<Uuid>,
    pub category: Option<CaseCategory>,
    pub status: Option<CaseStatus>,
    pub assigned_counselor_user_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub search: Option<String>,
    pub sort_by: Option<CaseSortBy>,
    pub sort_order: Option<SortOrder>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}
