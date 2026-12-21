use jiff::Timestamp;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DashboardSemesterDto {
    pub id: Uuid,
    pub name: String,
    pub academic_year_name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DashboardTodayDto {
    pub date: Date,
    pub is_weekly_holiday: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DashboardClassroomDto {
    pub id: Uuid,
    pub code: String,
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DashboardLessonDto {
    pub id: Uuid,
    pub start_time: String,
    pub end_time: String,
    pub subject_name: String,
    pub classroom_code: Option<String>,
    pub classroom_grade_name: Option<String>,
    pub employee_name: Option<String>,
    pub room: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DashboardAttendanceRecapDto {
    pub present: i64,
    pub absent: i64,
    pub late: i64,
    pub excused: i64,
    pub sick: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DashboardScoreDto {
    pub id: Uuid,
    pub subject_name: String,
    pub assessment_name: String,
    pub score: Option<f64>,
    pub max_score: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DashboardReportCardDto {
    pub id: Uuid,
    pub semester_name: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DashboardTeachingLoadDto {
    pub classroom_count: i64,
    pub subject_count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DashboardSupervisedClassroomDto {
    pub id: Uuid,
    pub code: String,
    pub name: Option<String>,
    pub student_count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DashboardUngradedAssessmentDto {
    pub id: Uuid,
    pub name: String,
    pub subject_name: String,
    pub classroom_code: String,
    pub graded_count: i64,
    pub student_count: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MyStudentDashboardDto {
    pub classroom: Option<DashboardClassroomDto>,
    pub today_lessons: Vec<DashboardLessonDto>,
    pub attendance: DashboardAttendanceRecapDto,
    pub latest_scores: Vec<DashboardScoreDto>,
    pub latest_report_card: Option<DashboardReportCardDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MyEmployeeDashboardDto {
    pub today_lessons: Vec<DashboardLessonDto>,
    pub load: DashboardTeachingLoadDto,
    pub supervised_classrooms: Vec<DashboardSupervisedClassroomDto>,
    pub ungraded_assessments: Vec<DashboardUngradedAssessmentDto>,
    pub ungraded_total: i64,
    pub unsubmitted_count: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MyDashboardDto {
    pub semester: Option<DashboardSemesterDto>,
    pub today: DashboardTodayDto,
    pub student: Option<MyStudentDashboardDto>,
    pub employee: Option<MyEmployeeDashboardDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScoreCompletenessDto {
    pub classroom_id: Uuid,
    pub classroom_name: String,
    pub filled: i64,
    pub expected: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InstitutionAttendanceTodayDto {
    pub present: i64,
    pub sick: i64,
    pub permit: i64,
    pub absent: i64,
    pub date: Timestamp,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InstitutionExamScoresDto {
    pub published: i64,
    pub unpublished: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InstitutionDashboardDto {
    pub semester: Option<DashboardSemesterDto>,
    pub score_completeness: Vec<ScoreCompletenessDto>,
    pub attendance_today: InstitutionAttendanceTodayDto,
    pub exam_scores: InstitutionExamScoresDto,
}
