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
pub enum BulkImportRowStatus {
    Success,
    Failed,
    Conflict,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BulkImportEmployeeRowDto {
    pub identifier: String,
    pub password: String,
    pub name: String,
    pub nik: String,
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
            identifier: row.identifier,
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
pub struct BulkImportEmployeeRowResultDto {
    pub row: usize,
    pub status: BulkImportRowStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identifier: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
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
        error: Option<String>,
    ) -> Self {
        let identifier = (!dto.identifier.is_empty()).then(|| dto.identifier.clone());
        Self {
            row,
            status,
            identifier,
            error,
            existing_id,
            data: Some(dto),
        }
    }

    pub(crate) fn success(row: usize, dto: BulkImportEmployeeRowDto) -> Self {
        Self::new(row, BulkImportRowStatus::Success, dto, None, None)
    }

    pub(crate) fn failed(row: usize, dto: BulkImportEmployeeRowDto, error: String) -> Self {
        Self::new(row, BulkImportRowStatus::Failed, dto, None, Some(error))
    }

    pub(crate) fn conflict(
        row: usize,
        dto: BulkImportEmployeeRowDto,
        existing_id: Option<Uuid>,
        error: String,
    ) -> Self {
        Self::new(
            row,
            BulkImportRowStatus::Conflict,
            dto,
            existing_id,
            Some(error),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BulkImportEmployeesResponseDto {
    pub total: usize,
    pub success: usize,
    pub failed: usize,
    pub conflict: usize,
    pub results: Vec<BulkImportEmployeeRowResultDto>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum ResolveBulkImportAction {
    Update,
    Skip,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ResolveBulkImportConflictDto {
    #[serde(default)]
    pub existing_id: Option<Uuid>,
    pub action: ResolveBulkImportAction,
    pub data: BulkImportEmployeeRowDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ResolveBulkImportConflictsDto {
    pub conflicts: Vec<ResolveBulkImportConflictDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ResolveBulkImportErrorDto {
    pub existing_id: String,
    pub error: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ResolveBulkImportResponseDto {
    pub total: usize,
    pub updated: usize,
    pub skipped: usize,
    pub failed: usize,
    pub errors: Vec<ResolveBulkImportErrorDto>,
}
