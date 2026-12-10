use std::collections::HashMap;

use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::models::{EnrollmentStatus, parse_ended_at};

pub const MAX_SEARCH_LIMIT: i64 = 2_000;
pub const DEFAULT_INTERNAL_LIMIT: i64 = 1_000;
pub const MAX_CLASSROOM_COUNT_IDS: usize = 500;
pub const MAX_SEMESTER_COUNT_IDS: usize = 200;
pub const MAX_ENROLLMENT_IDS: usize = 1_000;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateEnrollmentInput {
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BulkCreateEnrollmentInput {
    pub enrollments: Vec<CreateEnrollmentInput>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateEnrollmentInput {
    pub classroom_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub status: Option<EnrollmentStatus>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub ended_at: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub note: PatchField<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedUpdateEnrollment {
    pub classroom_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub status: Option<EnrollmentStatus>,
    pub ended_at: PatchField<DateTime<Utc>>,
    pub note: PatchField<String>,
}

impl UpdateEnrollmentInput {
    pub(crate) fn validate(self) -> Result<ValidatedUpdateEnrollment, AppError> {
        let ended_at = match self.ended_at {
            PatchField::Unchanged => PatchField::Unchanged,
            PatchField::Clear => PatchField::Clear,
            PatchField::Set(raw) => PatchField::Set(parse_ended_at(&raw)?),
        };
        let note = self.note.normalize();
        Ok(ValidatedUpdateEnrollment {
            classroom_id: self.classroom_id,
            semester_id: self.semester_id,
            status: self.status,
            ended_at,
            note,
        })
    }
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TransferEnrollmentInput {
    pub target_classroom_id: Uuid,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BulkTransferEnrollmentInput {
    pub enrollment_ids: Vec<Uuid>,
    pub target_classroom_id: Uuid,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DropEnrollmentInput {
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct ListEnrollmentsFilter {
    pub student_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub academic_year_id: Option<Uuid>,
    pub status: Option<EnrollmentStatus>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BulkCreateResultDto {
    pub created: usize,
    pub skipped: usize,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BulkTransferItemResultDto {
    pub id: Uuid,
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BulkTransferResultDto {
    pub results: Vec<BulkTransferItemResultDto>,
    pub success_count: usize,
    pub fail_count: usize,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SearchEnrollmentsInput {
    pub student_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CountByClassroomsInput {
    pub classroom_ids: Vec<Uuid>,
    pub semester_id: Uuid,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CountBySemestersInput {
    pub semester_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EnrollmentIdsInput {
    pub ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RolloverEnrollmentsInput {
    pub source_semester_id: Uuid,
    pub target_semester_id: Uuid,
    pub classroom_id_map: HashMap<Uuid, Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ClassroomCountDto {
    pub classroom_id: Uuid,
    pub count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SemesterCountDto {
    pub semester_id: Uuid,
    pub count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EnrollmentCountDto {
    pub count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RolloverResultDto {
    pub created: usize,
    pub skipped: usize,
}
