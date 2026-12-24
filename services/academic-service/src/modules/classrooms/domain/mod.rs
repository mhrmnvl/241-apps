pub(crate) mod context;
pub(crate) mod inputs;
pub(crate) mod roles;

use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::person_refs::EmployeePersonRef;

pub(crate) use inputs::{
    ClassroomListFilter, CopyClassroomsInput, CreateClassroomInput, UpdateClassroomInput,
    ValidatedCreateClassroom, ValidatedUpdateClassroom, clamp_subject_limit,
};

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomGradeRefDto {
    pub id: Uuid,
    pub level: i32,
    pub name: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomAcademicYearRefDto {
    pub id: Uuid,
    pub name: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomSupervisorInlineDto {
    pub id: Uuid,
    pub classroom_id: Uuid,
    pub employee_id: Uuid,
    pub semester_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employee: Option<EmployeePersonRef>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomDto {
    pub id: Uuid,
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
    pub code: String,
    pub name: Option<String>,
    pub capacity: i32,
    pub is_active: bool,
    pub display_name: String,
    pub grade: ClassroomGradeRefDto,
    pub academic_year: ClassroomAcademicYearRefDto,
    pub classroom_supervisors: Vec<ClassroomSupervisorInlineDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomDetailDto {
    pub id: Uuid,
    pub code: String,
    pub name: Option<String>,
    pub display_name: String,
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
    pub capacity: i32,
    pub grade_level: Option<i32>,
    pub grade_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomSummaryDto {
    pub id: Uuid,
    pub code: String,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GradeLevelRefDto {
    pub level: i32,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SupervisedClassroomDto {
    pub id: Uuid,
    pub code: String,
    pub name: Option<String>,
    pub grade_id: Uuid,
    pub grade_name: Option<String>,
    pub grade_level: Option<i32>,
}

#[derive(Debug, Clone, Copy, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SupervisesClassroomDto {
    pub supervises: bool,
}

#[derive(Debug, Clone, Copy, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CopyClassroomsResultDto {
    pub created: i64,
    pub skipped: i64,
}

#[derive(Debug, Clone)]
pub(crate) struct PagedClassrooms {
    pub items: Vec<ClassroomDto>,
    pub total: i64,
}
