use platform_core::error::AppError;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::day::Day;
use crate::shared::person_refs::EmployeePersonRef;

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScheduleSubjectRefDto {
    pub id: Uuid,
    pub code: Option<String>,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScheduleGradeRefDto {
    pub id: Uuid,
    pub level: i32,
    pub name: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScheduleClassroomRefDto {
    pub id: Uuid,
    pub code: String,
    pub name: Option<String>,
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
    pub capacity: i32,
    pub grade: ScheduleGradeRefDto,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScheduleTeachingAssignmentDto {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub classroom_id: Uuid,
    pub subject_id: Uuid,
    pub semester_id: Uuid,
    pub subject: ScheduleSubjectRefDto,
    pub classroom: ScheduleClassroomRefDto,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employee: Option<EmployeePersonRef>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScheduleTimeSlotRefDto {
    pub id: Uuid,
    pub name: String,
    pub start_time: String,
    pub end_time: String,
    pub order: i32,
    pub type_id: Uuid,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScheduleDto {
    pub id: Uuid,
    pub teaching_assignment_id: Uuid,
    pub time_slot_id: Uuid,
    pub day: Day,
    pub room: Option<String>,
    pub teaching_assignment: ScheduleTeachingAssignmentDto,
    pub time_slot: ScheduleTimeSlotRefDto,
}

#[derive(Debug, Clone)]
pub(crate) struct PagedSchedules {
    pub items: Vec<ScheduleDto>,
    pub total: i64,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MySchedulesDto {
    pub classroom: Vec<ScheduleDto>,
    pub teaching: Vec<ScheduleDto>,
}

#[derive(Debug, Clone, Copy, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BatchScheduleResultDto {
    pub created: i64,
    pub day: Day,
}

#[derive(Debug, Clone, Copy, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScheduleRefDto {
    pub id: Uuid,
    pub teaching_assignment_id: Uuid,
    pub time_slot_id: Uuid,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TimetableLessonDto {
    pub id: Uuid,
    pub start_time: String,
    pub end_time: String,
    pub order: i32,
    pub subject_name: String,
    pub classroom_code: String,
    pub classroom_grade_name: String,
    pub employee_user_id: Option<Uuid>,
    pub room: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ScheduleConflictInfo {
    pub employee_id: Uuid,
    pub subject_name: String,
    pub classroom_code: String,
    pub day: Day,
    pub time_slot_name: String,
}

fn describe_conflict(conflict: &ScheduleConflictInfo) -> String {
    format!(
        "{} ({}) hari {} {}",
        conflict.subject_name,
        conflict.classroom_code,
        conflict.day.indonesian_label(),
        conflict.time_slot_name
    )
}

pub(crate) fn classroom_conflict_error(conflict: &ScheduleConflictInfo) -> AppError {
    AppError::conflict(
        "SCHEDULE_CONFLICT",
        format!(
            "Kelas ini sudah ada pelajaran pada jam tersebut: {}.",
            describe_conflict(conflict)
        ),
    )
}

pub(crate) fn teacher_conflict_error(
    conflict: &ScheduleConflictInfo,
    teacher_name: Option<&str>,
) -> AppError {
    let label = teacher_name.unwrap_or("Guru ini");
    AppError::conflict(
        "SCHEDULE_CONFLICT",
        format!(
            "{label} sudah mengajar pada jam tersebut: {}.",
            describe_conflict(conflict)
        ),
    )
}
