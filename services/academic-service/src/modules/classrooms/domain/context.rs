use chrono::NaiveDate;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{ClassroomAcademicYearRefDto, ClassroomDto, ClassroomGradeRefDto};
use crate::shared::person_refs::{EmployeePersonRef, StudentPersonRef};

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomBasicRefDto {
    pub id: Uuid,
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
    pub code: String,
    pub name: Option<String>,
    pub capacity: i32,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomContextSemesterRefDto {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub type_id: Uuid,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub is_active: bool,
    pub academic_year: ClassroomAcademicYearRefDto,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomContextStructureDto {
    pub id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub president_id: Option<Uuid>,
    pub vice_president_id: Option<Uuid>,
    pub secretary_id: Option<Uuid>,
    pub treasurer_id: Option<Uuid>,
    pub classroom: ClassroomBasicRefDto,
    pub semester: ClassroomContextSemesterRefDto,
    pub president: Option<StudentPersonRef>,
    pub vice_president: Option<StudentPersonRef>,
    pub secretary: Option<StudentPersonRef>,
    pub treasurer: Option<StudentPersonRef>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomContextSupervisorDto {
    pub id: Uuid,
    pub classroom_id: Uuid,
    pub employee_id: Uuid,
    pub semester_id: Uuid,
    pub classroom: ClassroomBasicRefDto,
    pub semester: ClassroomContextSemesterRefDto,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employee: Option<EmployeePersonRef>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomContextSubjectRefDto {
    pub id: Uuid,
    pub code: Option<String>,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomContextClassroomRefDto {
    pub id: Uuid,
    pub code: String,
    pub name: Option<String>,
    pub grade_id: Uuid,
    pub academic_year_id: Uuid,
    pub capacity: i32,
    pub grade: ClassroomGradeRefDto,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomContextSubjectDto {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub subject_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub passing_score: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employee: Option<EmployeePersonRef>,
    pub subject: ClassroomContextSubjectRefDto,
    pub classroom: ClassroomContextClassroomRefDto,
    pub semester: ClassroomContextSemesterRefDto,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomContextDto {
    pub classroom: ClassroomDto,
    pub structure: Option<ClassroomContextStructureDto>,
    pub supervisor: Option<ClassroomContextSupervisorDto>,
    pub subjects: Vec<ClassroomContextSubjectDto>,
}
