use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListTeachingAssignmentsQuery {
    pub search: Option<String>,
    pub employee_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub subject_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListMyTeachingAssignmentsQuery {
    pub classroom_id: Option<Uuid>,
    pub subject_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TeachingAssignmentIdsRequest {
    pub ids: Vec<Uuid>,
}

#[expect(
    clippy::struct_field_names,
    reason = "query parameters map to classroomId, subjectId, and semesterId"
)]
#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FindTeachingAssignmentQuery {
    pub classroom_id: Uuid,
    pub subject_id: Uuid,
    pub semester_id: Uuid,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UnscheduledAssignmentsQuery {
    pub semester_id: Uuid,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmployeeSemesterQuery {
    pub employee_id: Uuid,
    pub semester_id: Uuid,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClassroomSemesterQuery {
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AcademicYearEmployeeIdsQuery {
    pub academic_year_id: Uuid,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TeachingAssignmentExistsQuery {
    pub employee_id: Option<Uuid>,
}
