use platform_core::error::Refusal;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::shared::excel::ParsedStudentRow;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExportStudentsQuery {
    pub search: Option<String>,
    #[param(value_type = Option<Uuid>)]
    pub classroom_id: Option<String>,
    #[param(value_type = Option<Uuid>)]
    pub grade_id: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BulkImportUploadForm {
    #[expect(dead_code, reason = "multipart schema for OpenAPI generation")]
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum BulkImportRowStatus {
    Success,
    Failed,
    Conflict,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BulkImportStudentRowDto {
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    pub name: String,
    pub nik: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gender: Option<String>,
    pub birth_place: String,
    pub birth_date: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grade: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub classroom_code: Option<String>,
    pub nis: String,
    pub nisn: String,
}

impl From<ParsedStudentRow> for BulkImportStudentRowDto {
    fn from(row: ParsedStudentRow) -> Self {
        Self {
            username: row.username,
            password: row.password,
            name: row.name,
            nik: row.nik,
            gender: row.gender,
            birth_place: row.birth_place,
            birth_date: row.birth_date,
            email: row.email,
            phone: row.phone,
            grade: row.grade,
            classroom_code: row.classroom_code,
            nis: row.nis,
            nisn: row.nisn,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BulkImportRowResultDto {
    pub row: usize,
    pub status: BulkImportRowStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    pub issues: Vec<Refusal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub existing_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<BulkImportStudentRowDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BulkImportStudentsResponseDto {
    pub total: usize,
    pub success: usize,
    pub failed: usize,
    pub conflict: usize,
    pub results: Vec<BulkImportRowResultDto>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub(crate) enum BulkImportResolveAction {
    Update,
    Skip,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ResolveBulkImportConflictDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub existing_id: Option<Uuid>,
    pub action: BulkImportResolveAction,
    pub data: BulkImportStudentRowDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ResolveBulkImportConflictsDto {
    pub conflicts: Vec<ResolveBulkImportConflictDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ResolveBulkImportErrorDto {
    pub index: usize,
    pub existing_id: String,
    pub error: Refusal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ResolveBulkImportResponseDto {
    pub total: usize,
    pub updated: usize,
    pub skipped: usize,
    pub failed: usize,
    pub errors: Vec<ResolveBulkImportErrorDto>,
}
