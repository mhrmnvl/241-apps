use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StudentStatusFilter {
    Active,
    Transferred,
    Dropped,
    Graduated,
}

impl StudentStatusFilter {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Active => "ACTIVE",
            Self::Transferred => "TRANSFERRED",
            Self::Dropped => "DROPPED",
            Self::Graduated => "GRADUATED",
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct StudentSearchQuery {
    pub search: Option<String>,
    pub status: Option<StudentStatusFilter>,
    pub grade_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentLookupRef {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    pub nisn: String,
    pub status: StudentStatusFilter,
    #[serde(default)]
    pub grade_id: Option<Uuid>,
    #[serde(default)]
    pub grade_name: Option<String>,
    #[serde(default)]
    pub full_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentRef {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    #[serde(default)]
    pub full_name: Option<String>,
}

#[derive(Debug, Default, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EnrollmentSearchQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub student_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub classroom_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub semester_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentEnrollmentRef {
    pub id: Uuid,
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub student_user_id: Option<Uuid>,
    #[serde(default)]
    pub student_nis: Option<String>,
    #[serde(default)]
    pub student_nisn: Option<String>,
    #[serde(default)]
    pub student_name: Option<String>,
}
