use serde::Deserialize;
use utoipa::IntoParams;

use crate::modules::students::domain::StudentStatus;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DirectoryQuery {
    #[param(value_type = Option<StudentStatus>)]
    pub status: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InternalSearchQuery {
    pub search: Option<String>,
    #[param(value_type = Option<StudentStatus>)]
    pub status: Option<String>,
    #[param(value_type = Option<Uuid>)]
    pub grade_id: Option<String>,
    #[param(value_type = Option<Uuid>)]
    pub classroom_id: Option<String>,
    #[param(value_type = Option<i64>)]
    pub limit: Option<String>,
}
