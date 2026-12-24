use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnrollmentSummary {
    pub id: Uuid,
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub status: Option<String>,
    pub student_user_id: Option<Uuid>,
    pub student_nis: Option<String>,
    pub student_nisn: Option<String>,
    pub student_gender: Option<String>,
    pub student_name: Option<String>,
    pub student_birth_place: Option<String>,
    pub student_birth_date: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomEnrollmentCount {
    pub classroom_id: Uuid,
    pub count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StudentPersonalDataParty {
    pub name: String,
    #[serde(default)]
    pub occupation: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ParentContactDto {
    pub relation: String,
    pub name: String,
    pub phone: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StudentPersonalDataSummary {
    pub id: Uuid,
    pub user_id: Uuid,
    #[serde(default)]
    pub child_order: Option<i32>,
    #[serde(default)]
    pub family_status: Option<String>,
    #[serde(default)]
    pub previous_school_name: Option<String>,
    #[serde(default)]
    pub admitted_at: Option<Date>,
    #[serde(default)]
    pub admitted_grade_name: Option<String>,
    #[serde(default)]
    pub father: Option<StudentPersonalDataParty>,
    #[serde(default)]
    pub mother: Option<StudentPersonalDataParty>,
    #[serde(default)]
    pub guardian: Option<StudentPersonalDataParty>,
    #[serde(default)]
    pub parent_contacts: Vec<ParentContactDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StudentRef {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RolloverCounts {
    pub created: i64,
    pub skipped: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueParticipantNumbersResult {
    pub issued: usize,
    pub skipped: Vec<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolStudentSnapshot {
    pub active_student_count: i64,
    pub graduated_student_count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StudentByUser {
    #[serde(default)]
    pub student_id: Option<Uuid>,
    #[serde(default)]
    pub status: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StudentDirectoryRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    #[serde(default)]
    pub nisn: String,
    #[serde(default)]
    pub active_classroom_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StudentOption {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    #[serde(default)]
    pub nisn: Option<String>,
    pub status: String,
    #[serde(default)]
    pub grade_id: Option<Uuid>,
    #[serde(default)]
    pub grade_name: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct StudentOptionsQuery {
    pub search: Option<String>,
    pub status: Option<String>,
    pub grade_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnrollStudentResult {
    pub student_id: Uuid,
    pub parents_linked: i64,
    pub enrollment_created: bool,
    pub already_enrolled: bool,
}
