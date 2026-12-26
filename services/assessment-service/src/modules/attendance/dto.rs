use jiff::Timestamp;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::types::AttendanceStatus;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceSubjectRefDto {
    pub id: Uuid,
    pub code: Option<String>,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceClassroomRefDto {
    pub id: Uuid,
    pub code: String,
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceTeachingAssignmentDto {
    pub id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<AttendanceSubjectRefDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub classroom: Option<AttendanceClassroomRefDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceScheduleDto {
    pub id: Uuid,
    pub teaching_assignment_id: Uuid,
    pub time_slot_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub teaching_assignment: Option<AttendanceTeachingAssignmentDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceUserProfileDto {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceUserDto {
    pub id: Uuid,
    pub username: String,
    pub is_active: bool,
    pub profile: Option<AttendanceUserProfileDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceStudentRefDto {
    pub id: Uuid,
    pub user_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<AttendanceUserDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceEnrollmentDto {
    pub id: Uuid,
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub student: Option<AttendanceStudentRefDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceDto {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule: Option<AttendanceScheduleDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enrollment: Option<AttendanceEnrollmentDto>,
    pub id: Uuid,
    pub enrollment_id: Uuid,
    pub schedule_id: Option<Uuid>,
    pub date: Date,
    pub status: AttendanceStatus,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceBulkResultDto {
    pub saved: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceRecapDto {
    pub enrollment_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub student_name: Option<String>,
    #[serde(rename = "PRESENT")]
    pub present: i64,
    #[serde(rename = "SICK")]
    pub sick: i64,
    #[serde(rename = "EXCUSED")]
    pub excused: i64,
    #[serde(rename = "ABSENT")]
    pub absent: i64,
    #[serde(rename = "LATE")]
    pub late: i64,
    pub total: i64,
    pub percentage: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassAttendanceRecapDto {
    pub class_percentage: f64,
    pub students: Vec<AttendanceRecapDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceTrendDto {
    pub year: i32,
    pub month: i32,
    pub month_label: String,
    #[serde(rename = "PRESENT")]
    pub present: i64,
    #[serde(rename = "SICK")]
    pub sick: i64,
    #[serde(rename = "EXCUSED")]
    pub excused: i64,
    #[serde(rename = "ABSENT")]
    pub absent: i64,
    #[serde(rename = "LATE")]
    pub late: i64,
    pub total: i64,
    pub percentage: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum AttendanceSuggestedStatus {
    Present,
    Late,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceSuggestionItemDto {
    pub enrollment_id: Uuid,
    pub suggested_status: AttendanceSuggestedStatus,
    pub check_in_at: Option<Timestamp>,
    pub late_minutes: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceSuggestionsDto {
    #[schema(format = Date)]
    pub date: String,
    pub suggestions: Vec<AttendanceSuggestionItemDto>,
    pub unscanned_enrollment_ids: Vec<Uuid>,
    pub available: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceClassroomDto {
    pub id: Uuid,
    pub code: String,
    pub grade_id: Option<Uuid>,
    pub grade_name: Option<String>,
    pub grade_level: Option<i32>,
    pub can_manage: bool,
}
