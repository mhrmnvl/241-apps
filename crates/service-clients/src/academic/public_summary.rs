use jiff::civil::Date;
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
pub struct SchoolAcademicScheduleSnapshot {
    #[schema(minimum = 1, maximum = 7)]
    pub day_of_week: i32,
    #[schema(example = "08:00")]
    pub start_time: String,
    #[schema(example = "10:00")]
    pub end_time: String,
    #[serde(default)]
    pub place: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolAcademicExtracurricularSnapshot {
    pub id: Uuid,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub schedules: Vec<SchoolAcademicScheduleSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolAcademicAchievementSnapshot {
    pub name: String,
    pub field_name: Option<String>,
    pub level_name: Option<String>,
    pub rank: Option<String>,
    pub achieved_on: Option<Date>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolAcademicCalendarEntrySnapshot {
    pub title: String,
    pub type_name: String,
    pub start_date: Date,
    pub end_date: Date,
    #[schema(example = "08:00")]
    pub start_time: Option<String>,
    #[schema(example = "11:00")]
    pub end_time: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolAcademicSlotSnapshot {
    pub order: i32,
    #[schema(example = "07:00")]
    pub start_time: String,
    #[schema(example = "07:40")]
    pub end_time: String,
    pub name: String,
    pub is_lesson: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SchoolAcademicDay {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolAcademicDaySnapshot {
    pub day: SchoolAcademicDay,
    pub slots: Vec<SchoolAcademicSlotSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolAcademicTimetableSnapshot {
    pub classroom_name: String,
    pub days: Vec<SchoolAcademicDaySnapshot>,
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
    #[serde(default)]
    pub achievements: Vec<SchoolAcademicAchievementSnapshot>,
    #[serde(default)]
    pub timetable: Vec<SchoolAcademicTimetableSnapshot>,
    #[serde(default)]
    pub calendar: Vec<SchoolAcademicCalendarEntrySnapshot>,
}
