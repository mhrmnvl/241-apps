use jiff::civil::Date;
use platform_core::auth::AuthenticatedUser;
use platform_core::gender::UserGender;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::enums::{FamilyStatus, StudentStatus};
use crate::clients::academic_lookup::{
    ContextClassroomItem, ContextStructureItem, ContextSupervisorItem, ContextTeachingAssignment,
    SemesterContext,
};
use crate::modules::enrollments::domain::EnrollmentDto;
use crate::shared::personal::{PersonalDto, may_read_personal};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
#[schema(as = SemesterContext)]
pub struct MySemesterDto {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    #[serde(default)]
    pub academic_year_name: Option<String>,
    #[serde(default)]
    pub type_id: Option<Uuid>,
    #[serde(default)]
    pub type_name: Option<String>,
    #[serde(default)]
    pub is_active: bool,
    #[serde(default)]
    pub sequence: i32,
}

impl From<SemesterContext> for MySemesterDto {
    fn from(semester: SemesterContext) -> Self {
        Self {
            id: semester.id,
            academic_year_id: semester.academic_year_id,
            academic_year_name: semester.academic_year_name,
            type_id: semester.type_id,
            type_name: semester.type_name,
            is_active: semester.is_active,
            sequence: semester.sequence,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentUserProfileDto {
    pub name: Option<String>,
    #[schema(value_type = Option<UserGender>)]
    pub gender: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentUserDto {
    pub id: Uuid,
    pub username: String,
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
    pub admitted_at: Option<Date>,
    pub admitted_grade_id: Option<Uuid>,
    pub user: StudentUserDto,
    pub personal: Option<PersonalDto>,
    pub grade: Option<StudentGradeDto>,
    pub enrollments: Vec<StudentEnrollmentItemDto>,
}

impl StudentDto {
    pub(crate) fn for_reader(mut self, user: &AuthenticatedUser) -> Self {
        self.personal = self.personal.filter(|_| may_read_personal(user));
        self
    }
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
    pub semester: Option<MySemesterDto>,
    pub structure: Option<ContextStructureItem>,
    pub supervisor: Option<ContextSupervisorItem>,
    pub classmates: Vec<EnrollmentDto>,
    pub subjects: Vec<ContextTeachingAssignment>,
}
