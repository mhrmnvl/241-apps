use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SearchStudentsQuery {
    pub search: Option<String>,
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentReferenceDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    pub nisn: Option<String>,
    pub status: String,
    pub full_name: Option<String>,
    pub grade_id: Option<Uuid>,
    pub grade_name: Option<String>,
    pub classroom_id: Option<Uuid>,
    pub classroom_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentContextDto {
    pub student_id: Uuid,
    pub student_user_id: Uuid,
    pub nis: String,
    pub full_name: String,
    pub classroom_id: Option<Uuid>,
    pub classroom_name: Option<String>,
    pub father_name: Option<String>,
    pub mother_name: Option<String>,
    pub guardian_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmployeeReferenceDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nip: Option<String>,
    pub positions: Vec<String>,
    pub full_name: Option<String>,
}
