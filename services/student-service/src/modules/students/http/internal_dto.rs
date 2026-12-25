use serde::Deserialize;
use utoipa::IntoParams;

use crate::modules::students::domain::StudentStatus;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DirectoryQuery {
    #[param(value_type = Option<StudentStatus>)]
    pub status: Option<String>,
}
