use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ContextProfileName {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ContextUserRef {
    pub id: Uuid,
    pub username: String,
    pub is_active: bool,
    #[serde(default)]
    pub profile: Option<ContextProfileName>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ContextEmployeeRef {
    pub id: Uuid,
    pub user_id: Uuid,
    #[serde(default)]
    pub nip: Option<String>,
    #[serde(default)]
    pub user: Option<ContextUserRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ContextStudentRef {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    #[serde(default)]
    pub user: Option<ContextUserRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ContextAcademicYearRef {
    pub id: Uuid,
    pub name: String,
    #[serde(default)]
    pub is_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ContextGradeRef {
    pub id: Uuid,
    pub level: i32,
    pub name: String,
    #[serde(default)]
    pub is_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ContextSemesterRef {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub type_id: Uuid,
    pub is_active: bool,
    #[serde(default)]
    #[schema(format = Date)]
    pub start_date: Option<String>,
    #[serde(default)]
    #[schema(format = Date)]
    pub end_date: Option<String>,
    #[serde(default)]
    pub academic_year: Option<ContextAcademicYearRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ContextClassroomRef {
    pub id: Uuid,
    pub code: String,
    #[serde(default)]
    pub name: Option<String>,
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
    #[serde(default)]
    pub capacity: i32,
    #[serde(default)]
    pub is_active: Option<bool>,
    #[serde(default)]
    pub grade: Option<ContextGradeRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ContextSupervisorItem {
    pub id: Uuid,
    pub classroom_id: Uuid,
    pub employee_id: Uuid,
    pub semester_id: Uuid,
    #[serde(default)]
    pub employee: Option<ContextEmployeeRef>,
    #[serde(default)]
    pub classroom: Option<ContextClassroomRef>,
    #[serde(default)]
    pub semester: Option<ContextSemesterRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ContextClassroomItem {
    pub id: Uuid,
    pub code: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub display_name: String,
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
    #[serde(default)]
    pub capacity: i32,
    #[serde(default)]
    pub is_active: Option<bool>,
    #[serde(default)]
    pub academic_year: Option<ContextAcademicYearRef>,
    #[serde(default)]
    pub grade: Option<ContextGradeRef>,
    #[serde(default)]
    pub classroom_supervisors: Option<Vec<ContextSupervisorItem>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ContextStructureItem {
    pub id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    #[serde(default)]
    pub president_id: Option<Uuid>,
    #[serde(default)]
    pub vice_president_id: Option<Uuid>,
    #[serde(default)]
    pub secretary_id: Option<Uuid>,
    #[serde(default)]
    pub treasurer_id: Option<Uuid>,
    #[serde(default)]
    pub president: Option<ContextStudentRef>,
    #[serde(default)]
    pub vice_president: Option<ContextStudentRef>,
    #[serde(default)]
    pub secretary: Option<ContextStudentRef>,
    #[serde(default)]
    pub treasurer: Option<ContextStudentRef>,
    #[serde(default)]
    pub classroom: Option<ContextClassroomRef>,
    #[serde(default)]
    pub semester: Option<ContextSemesterRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ContextSubjectRef {
    pub id: Uuid,
    pub name: String,
    #[serde(default)]
    pub code: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ContextTeachingAssignment {
    pub id: Uuid,
    pub classroom_id: Uuid,
    pub employee_id: Uuid,
    pub semester_id: Uuid,
    pub subject_id: Uuid,
    #[serde(default)]
    pub passing_score: Option<f64>,
    #[serde(default)]
    pub classroom: Option<ContextClassroomRef>,
    #[serde(default)]
    pub employee: Option<ContextEmployeeRef>,
    #[serde(default)]
    pub semester: Option<ContextSemesterRef>,
    #[serde(default)]
    pub subject: Option<ContextSubjectRef>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomContext {
    pub classroom: ContextClassroomItem,
    #[serde(default)]
    pub structure: Option<ContextStructureItem>,
    #[serde(default)]
    pub supervisor: Option<ContextSupervisorItem>,
    pub subjects: Vec<ContextTeachingAssignment>,
}
