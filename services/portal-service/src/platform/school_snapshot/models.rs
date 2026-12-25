use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolAddressPartsSnapshot {
    pub street: String,
    pub rt: String,
    pub rw: String,
    pub village: String,
    pub district: String,
    pub city: String,
    pub province: String,
    pub postal_code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolSocialMediaSnapshot {
    pub name: String,
    pub base_url: String,
    pub username: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolIdentitySnapshot {
    pub name: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub nsm: Option<String>,
    #[serde(default)]
    pub npsn: Option<String>,
    #[serde(default)]
    pub address: Option<String>,
    #[serde(default)]
    pub surname: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub type_name: Option<String>,
    #[serde(default)]
    pub website: Option<String>,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    #[serde(default)]
    pub address_parts: Option<SchoolAddressPartsSnapshot>,
    #[serde(default)]
    pub social_medias: Vec<SchoolSocialMediaSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolAcademicYearSnapshot {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolAcademicSubjectSnapshot {
    #[serde(default)]
    pub code: Option<String>,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolAcademicSubjectGroupSnapshot {
    pub label: Option<String>,
    pub subjects: Vec<SchoolAcademicSubjectSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolAcademicGradeSnapshot {
    pub id: Uuid,
    pub name: String,
    pub level: i32,
    #[serde(default)]
    pub curriculum_name: Option<String>,
    pub subject_groups: Vec<SchoolAcademicSubjectGroupSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolAcademicExtracurricularSnapshot {
    pub id: Uuid,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolAcademicSnapshot {
    #[serde(default)]
    pub academic_year: Option<SchoolAcademicYearSnapshot>,
    pub curricula: Vec<String>,
    #[serde(default)]
    pub primary_curriculum_name: Option<String>,
    pub classroom_count: i64,
    pub classrooms: Vec<String>,
    pub subject_count: i64,
    pub grades: Vec<SchoolAcademicGradeSnapshot>,
    pub extracurriculars: Vec<SchoolAcademicExtracurricularSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolLeadershipMemberDto {
    pub user_id: Uuid,
    pub name: Option<String>,
    pub position_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolEmployeeSnapshot {
    pub total_employees: i64,
    pub teacher_count: i64,
    pub staff_count: i64,
    pub leadership: Vec<SchoolLeadershipMemberDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolStudentSnapshot {
    pub active_student_count: i64,
    pub graduated_student_count: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
#[schema(as = SchoolLiveSnapshotDto)]
pub struct SchoolSnapshot {
    pub identity: Option<SchoolIdentitySnapshot>,
    pub academic: Option<SchoolAcademicSnapshot>,
    pub employee: Option<SchoolEmployeeSnapshot>,
    pub student: Option<SchoolStudentSnapshot>,
    pub synced_at: Timestamp,
}

pub type SchoolLiveSnapshotDto = SchoolSnapshot;
