use platform_core::error::Refusal;
use platform_core::gender::UserGender;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::excel::parser::ParsedEmployeeRow;

#[derive(Debug, Clone, Default)]
pub(crate) struct ExportEmployeesFilter {
    pub search: Option<String>,
    pub employment_type_id: Option<Uuid>,
    pub is_active: Option<bool>,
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
pub(crate) struct BulkImportEmployeeRowDto {
    pub username: String,
    pub password: String,
    pub name: String,
    pub nik: String,
    #[schema(value_type = UserGender)]
    pub gender: String,
    pub birth_place: String,
    pub birth_date: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nip: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nuptk: Option<String>,
    pub employment_type_code: String,
}

impl From<ParsedEmployeeRow> for BulkImportEmployeeRowDto {
    fn from(row: ParsedEmployeeRow) -> Self {
        Self {
            username: row.username,
            password: row.password,
            name: row.name,
            nik: row.nik,
            gender: row.gender.unwrap_or_default(),
            birth_place: row.birth_place,
            birth_date: row.birth_date,
            email: row.email,
            phone: row.phone,
            nip: row.nip,
            nuptk: row.nuptk,
            employment_type_code: row.employment_type_code,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BulkImportEmployeeRowResultDto {
    pub row: usize,
    pub status: BulkImportRowStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    pub issues: Vec<Refusal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub existing_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<BulkImportEmployeeRowDto>,
}

impl BulkImportEmployeeRowResultDto {
    fn new(
        row: usize,
        status: BulkImportRowStatus,
        dto: BulkImportEmployeeRowDto,
        existing_id: Option<Uuid>,
        issues: Vec<Refusal>,
    ) -> Self {
        let username = (!dto.username.is_empty()).then(|| dto.username.clone());
        Self {
            row,
            status,
            username,
            issues,
            existing_id,
            data: Some(dto),
        }
    }

    pub(crate) fn success(row: usize, dto: BulkImportEmployeeRowDto) -> Self {
        Self::new(row, BulkImportRowStatus::Success, dto, None, Vec::new())
    }

    pub(crate) fn failed(row: usize, dto: BulkImportEmployeeRowDto, issues: Vec<Refusal>) -> Self {
        Self::new(row, BulkImportRowStatus::Failed, dto, None, issues)
    }

    pub(crate) fn conflict(
        row: usize,
        dto: BulkImportEmployeeRowDto,
        existing_id: Option<Uuid>,
        issue: Refusal,
    ) -> Self {
        Self::new(
            row,
            BulkImportRowStatus::Conflict,
            dto,
            existing_id,
            vec![issue],
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BulkImportEmployeesResponseDto {
    pub total: usize,
    pub success: usize,
    pub failed: usize,
    pub conflict: usize,
    pub results: Vec<BulkImportEmployeeRowResultDto>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ResolveBulkImportAction {
    Update,
    Skip,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ResolveBulkImportConflictDto {
    #[serde(default)]
    pub existing_id: Option<Uuid>,
    pub action: ResolveBulkImportAction,
    pub data: BulkImportEmployeeRowDto,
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
