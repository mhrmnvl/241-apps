use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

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
