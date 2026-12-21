use std::fmt;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::date::parse_flexible_date;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EnrollmentStatus {
    Active,
    Promoted,
    Repeated,
    Transferred,
    Dropped,
    Graduated,
}

impl EnrollmentStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Active => "ACTIVE",
            Self::Promoted => "PROMOTED",
            Self::Repeated => "REPEATED",
            Self::Transferred => "TRANSFERRED",
            Self::Dropped => "DROPPED",
            Self::Graduated => "GRADUATED",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, AppError> {
        match raw {
            "ACTIVE" => Ok(Self::Active),
            "PROMOTED" => Ok(Self::Promoted),
            "REPEATED" => Ok(Self::Repeated),
            "TRANSFERRED" => Ok(Self::Transferred),
            "DROPPED" => Ok(Self::Dropped),
            "GRADUATED" => Ok(Self::Graduated),
            _ => Err(AppError::internal(format!(
                "unknown enrollment status {raw}"
            ))),
        }
    }
}

impl fmt::Display for EnrollmentStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

pub fn classroom_display_name(grade_name: Option<&str>, classroom_name: Option<&str>) -> String {
    let grade = grade_name.filter(|value| !value.is_empty());
    let name = classroom_name.filter(|value| !value.is_empty());
    match (grade, name) {
        (Some(g), Some(n)) => format!("{g} {n}"),
        (Some(g), None) => g.to_owned(),
        (None, Some(n)) => n.to_owned(),
        (None, None) => String::new(),
    }
}

pub(crate) fn capacity_lock_key(classroom_id: Uuid, semester_id: Uuid) -> String {
    format!("enroll-cap:{classroom_id}:{semester_id}")
}

pub(crate) fn parse_ended_at(raw: &str) -> Result<Timestamp, AppError> {
    let trimmed = raw.trim();
    if let Ok(ts) = trimmed.parse::<Timestamp>() {
        return Ok(ts);
    }
    let date = parse_flexible_date(trimmed)?;
    TimeZone::UTC
        .to_timestamp(date.at(0, 0, 0, 0))
        .map_err(|_| AppError::bad_request("Format tanggal tidak valid"))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EnrollmentStudentProfileDto {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EnrollmentStudentUserDto {
    pub id: Uuid,
    pub identifier: String,
    pub is_active: bool,
    pub profile: Option<EnrollmentStudentProfileDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EnrollmentStudentDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<EnrollmentStudentUserDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EnrollmentClassroomGradeDto {
    pub level: i32,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EnrollmentClassroomDto {
    pub id: Uuid,
    pub code: String,
    pub name: Option<String>,
    pub display_name: String,
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
    pub capacity: i32,
    pub grade: Option<EnrollmentClassroomGradeDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EnrollmentSemesterTypeDto {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EnrollmentSemesterAcademicYearDto {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EnrollmentSemesterDto {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub is_active: bool,
    #[serde(rename = "type")]
    pub semester_type: Option<EnrollmentSemesterTypeDto>,
    pub academic_year: Option<EnrollmentSemesterAcademicYearDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EnrollmentDto {
    pub id: Uuid,
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub enrolled_at: Timestamp,
    pub status: EnrollmentStatus,
    pub ended_at: Option<Timestamp>,
    pub note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub student: Option<EnrollmentStudentDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub classroom: Option<EnrollmentClassroomDto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub semester: Option<EnrollmentSemesterDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ActiveEnrollmentSummaryDto {
    pub id: Uuid,
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub status: Option<EnrollmentStatus>,
    pub student_user_id: Option<Uuid>,
    pub student_nis: Option<String>,
    pub student_nisn: Option<String>,
    pub student_gender: Option<String>,
    pub student_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub student_birth_place: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub student_birth_date: Option<String>,
}
