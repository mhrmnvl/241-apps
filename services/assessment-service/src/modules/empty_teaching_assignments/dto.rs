use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::clients::academic_lookup::UnscheduledAssignment;

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct AssignmentSemesterDto {
    pub id: Uuid,
    pub name: String,
    pub is_active: bool,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct EmptyTeachingAssignmentListDto {
    pub semesters: Vec<AssignmentSemesterDto>,
    pub semester_id: Option<Uuid>,
    pub assignments: Vec<EmptyTeachingAssignmentDto>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct EmptyTeachingAssignmentDto {
    pub id: Uuid,
    pub teacher_name: String,
    pub classroom_code: String,
    pub subject_name: String,
    pub version: String,
    pub pending: bool,
}

impl EmptyTeachingAssignmentDto {
    pub(super) fn new(row: UnscheduledAssignment, pending: bool) -> Self {
        Self {
            id: row.id,
            teacher_name: row.teacher_name,
            classroom_code: row.classroom_code,
            subject_name: row.subject_name,
            version: row.version,
            pending,
        }
    }
}
