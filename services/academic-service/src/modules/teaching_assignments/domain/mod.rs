pub(crate) mod inputs;

use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::person_refs::{EmployeePersonRef, UserRefDto};

pub(crate) use inputs::{
    CreateTeachingAssignmentInput, TeachingAssignmentListFilter, UpdateTeachingAssignmentInput,
    ValidatedCreateTeachingAssignment, ValidatedUpdateTeachingAssignment,
};

pub(crate) const SKIP_ALREADY_ASSIGNED: &str = "ALREADY_ASSIGNED";

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TeachingAssignmentEmployeeDto {
    pub id: Uuid,
    pub user_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<UserRefDto>,
}

impl From<EmployeePersonRef> for TeachingAssignmentEmployeeDto {
    fn from(value: EmployeePersonRef) -> Self {
        Self {
            id: value.id,
            user_id: value.user_id,
            user: value.user,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TeachingAssignmentSubjectRefDto {
    pub id: Uuid,
    pub code: Option<String>,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TeachingAssignmentGradeRefDto {
    pub id: Uuid,
    pub level: i32,
    pub name: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TeachingAssignmentClassroomRefDto {
    pub id: Uuid,
    pub code: String,
    pub name: Option<String>,
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
    pub capacity: i32,
    pub curriculum_name: Option<String>,
    pub grade: TeachingAssignmentGradeRefDto,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TeachingAssignmentAcademicYearRefDto {
    pub id: Uuid,
    pub name: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TeachingAssignmentSemesterRefDto {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub type_id: Uuid,
    pub start_date: Option<Date>,
    pub end_date: Option<Date>,
    pub is_active: bool,
    pub academic_year: TeachingAssignmentAcademicYearRefDto,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TeachingAssignmentDto {
    pub id: Uuid,
    pub can_change_scope: bool,
    pub employee_id: Uuid,
    pub subject_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub passing_score: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employee: Option<TeachingAssignmentEmployeeDto>,
    pub subject: TeachingAssignmentSubjectRefDto,
    pub classroom: TeachingAssignmentClassroomRefDto,
    pub semester: TeachingAssignmentSemesterRefDto,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SkippedClassroomDto {
    pub classroom_id: Uuid,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateTeachingAssignmentsResultDto {
    pub created: Vec<TeachingAssignmentDto>,
    pub skipped: Vec<SkippedClassroomDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TeachingAssignmentDetailDto {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub classroom_id: Uuid,
    pub subject_id: Uuid,
    pub semester_id: Uuid,
    pub subject_code: Option<String>,
    pub subject_name: String,
    pub classroom_code: String,
    pub classroom_name: Option<String>,
    pub classroom_grade_id: Uuid,
    pub classroom_academic_year_id: Uuid,
    pub passing_score: Option<i32>,
    pub employee_user_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TeachingAssignmentRefDto {
    pub id: Uuid,
}

#[derive(Debug, Clone, Copy, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TeachingLoadDto {
    pub classroom_count: i64,
    pub subject_count: i64,
}

#[derive(Debug, Clone, Copy, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TeachingAssignmentExistsDto {
    pub exists: bool,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UnscheduledAssignmentDto {
    pub id: Uuid,
    pub classroom_id: Uuid,
    pub subject_id: Uuid,
    pub semester_id: Uuid,
    pub teacher_name: String,
    pub classroom_code: String,
    pub subject_name: String,
    pub version: String,
    pub has_other_assignment: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RemoveEmptyAssignmentRequest {
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub version: String,
    pub has_other_assignment: bool,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssignmentRemovalDto {
    pub removed: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct PagedTeachingAssignments {
    pub items: Vec<TeachingAssignmentDto>,
    pub total: i64,
}
