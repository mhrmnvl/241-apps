use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::enums::{FamilyStatus, StudentStatus};
use crate::modules::enrollments::domain::EnrollmentDto;
use crate::platform::academic_types::{
    ContextClassroomItem, ContextStructureItem, ContextSupervisorItem, ContextTeachingAssignment,
    SemesterContext,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentUserProfileDto {
    pub name: Option<String>,
    pub nik: Option<String>,
    pub gender: Option<String>,
    pub birth_place: Option<String>,
    pub birth_date: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentUserDto {
    pub id: Uuid,
    pub identifier: String,
    pub is_active: bool,
    pub profile: Option<StudentUserProfileDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentGradeDto {
    pub id: Uuid,
    pub name: String,
    pub level: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentEnrollmentClassroomDto {
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentEnrollmentItemDto {
    pub classroom: StudentEnrollmentClassroomDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    pub nisn: String,
    pub status: StudentStatus,
    pub grade_id: Option<Uuid>,
    pub child_order: Option<i32>,
    pub sibling_count: Option<i32>,
    pub family_status: Option<FamilyStatus>,
    pub previous_school_name: Option<String>,
    pub previous_school_npsn: Option<String>,
    pub previous_school_address: Option<String>,
    pub admitted_at: Option<NaiveDate>,
    pub admitted_grade_id: Option<Uuid>,
    pub user: StudentUserDto,
    pub grade: Option<StudentGradeDto>,
    pub enrollments: Vec<StudentEnrollmentItemDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentCreatedDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    pub nisn: String,
    pub status: StudentStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grade_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EnrollExistingAccountResultDto {
    pub student_id: Uuid,
    pub parents_linked: i64,
    pub enrollment_created: bool,
    pub already_enrolled: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MyClassroomDto {
    pub classroom: ContextClassroomItem,
    pub semester: Option<SemesterContext>,
    pub structure: Option<ContextStructureItem>,
    pub supervisor: Option<ContextSupervisorItem>,
    pub classmates: Vec<EnrollmentDto>,
    pub subjects: Vec<ContextTeachingAssignment>,
}
