use serde::{Deserialize, Deserializer, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

fn semester_type_label<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let name = Option::<String>::deserialize(deserializer)?;
    Ok(
        name.map(|name| match name.trim().to_ascii_uppercase().as_str() {
            "ODD" => "Ganjil".to_owned(),
            "EVEN" => "Genap".to_owned(),
            _ => name,
        }),
    )
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PassingScoreQuery {
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
    pub subject_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedPassingScore {
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
    pub subject_id: Uuid,
    pub passing_score: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AcademicSettingSummary {
    #[serde(default)]
    pub default_passing_score: Option<i32>,
    pub weekly_holidays: Vec<i32>,
    #[serde(default)]
    pub school_name: Option<String>,
    #[serde(default)]
    pub school_address: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SemesterSummary {
    pub id: Uuid,
    #[serde(default, deserialize_with = "semester_type_label")]
    pub type_name: Option<String>,
    #[serde(default)]
    pub academic_year_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomSummary {
    pub id: Uuid,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub grade_id: Option<Uuid>,
    #[serde(default)]
    pub grade_level: Option<i32>,
    #[serde(default)]
    pub grade_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ActiveSemester {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    #[serde(default, deserialize_with = "semester_type_label")]
    pub type_name: Option<String>,
    #[serde(default)]
    pub academic_year_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TeachingAssignmentDetail {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub classroom_id: Uuid,
    pub subject_id: Uuid,
    pub semester_id: Uuid,
    #[serde(default)]
    pub subject_code: Option<String>,
    pub subject_name: String,
    pub classroom_code: String,
    #[serde(default)]
    pub classroom_name: Option<String>,
    pub classroom_grade_id: Uuid,
    pub classroom_academic_year_id: Uuid,
    #[serde(default)]
    pub passing_score: Option<i32>,
    #[serde(default)]
    pub employee_user_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TeachingLoad {
    pub classroom_count: i64,
    pub subject_count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SupervisedClassroom {
    pub id: Uuid,
    pub code: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub grade_id: Option<Uuid>,
    #[serde(default)]
    pub grade_name: Option<String>,
    #[serde(default)]
    pub grade_level: Option<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct HomeroomSupervisor {
    pub employee_id: Uuid,
    pub user_id: Uuid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleRef {
    pub id: Uuid,
    pub teaching_assignment_id: Uuid,
    pub time_slot_id: Uuid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LessonScope {
    Classroom(Uuid),
    Employee(Uuid),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TimetableLesson {
    pub id: Uuid,
    pub start_time: String,
    pub end_time: String,
    pub order: i32,
    pub subject_name: String,
    pub classroom_code: String,
    #[serde(default)]
    pub classroom_grade_name: Option<String>,
    #[serde(default)]
    pub employee_user_id: Option<Uuid>,
    #[serde(default)]
    pub room: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentAchievement {
    pub enrollment_id: Uuid,
    pub name: String,
    #[serde(default)]
    pub field_name: Option<String>,
    #[serde(default)]
    pub level_name: Option<String>,
    #[serde(default)]
    pub rank: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SubjectNameRef {
    pub id: Uuid,
    #[serde(default)]
    pub code: Option<String>,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SubjectPlacementRef {
    pub subject_id: Uuid,
    #[serde(default)]
    pub parent_label: Option<String>,
    pub sort_order: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExtracurricularRoster {
    pub id: Uuid,
    pub name: String,
    #[serde(default)]
    pub supervisor_employee_id: Option<Uuid>,
    pub enrollment_ids: Vec<Uuid>,
}
