use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::modules::student_parents::domain::ParentRelation;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListStudentParentsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub student_id: Option<Uuid>,
    pub parent_id: Option<Uuid>,
    pub relation: Option<ParentRelation>,
    pub is_primary: Option<bool>,
    pub search: Option<String>,
}
