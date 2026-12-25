use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::domain::DocumentTypeRow;
use crate::shared::enums::AdmissionDocumentRequirement;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DocumentTypeDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub is_required: bool,
    pub requirement: AdmissionDocumentRequirement,
    pub late_due_months: Option<i32>,
    pub is_active: bool,
    pub sort_order: i32,
    pub document_count: i64,
}

impl From<DocumentTypeRow> for DocumentTypeDto {
    fn from(row: DocumentTypeRow) -> Self {
        Self {
            id: row.id,
            code: row.code,
            name: row.name,
            is_required: row.is_required,
            requirement: row.requirement,
            late_due_months: row.late_due_months,
            is_active: row.is_active,
            sort_order: row.sort_order,
            document_count: row.document_count,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DocumentTypeSummaryDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub is_required: bool,
    pub requirement: AdmissionDocumentRequirement,
    pub late_due_months: Option<i32>,
    pub sort_order: i32,
    pub is_active: bool,
}

impl From<DocumentTypeRow> for DocumentTypeSummaryDto {
    fn from(row: DocumentTypeRow) -> Self {
        Self {
            id: row.id,
            code: row.code,
            name: row.name,
            is_required: row.is_required,
            requirement: row.requirement,
            late_due_months: row.late_due_months,
            sort_order: row.sort_order,
            is_active: row.is_active,
        }
    }
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateDocumentTypeRequest {
    pub name: String,
    #[serde(default)]
    pub requirement: Option<AdmissionDocumentRequirement>,
    #[serde(default)]
    pub late_due_months: Option<i32>,
    #[serde(default)]
    pub is_required: Option<bool>,
    pub is_active: bool,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateDocumentTypeRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub requirement: Option<AdmissionDocumentRequirement>,
    #[serde(default)]
    #[schema(value_type = Option<i32>)]
    pub late_due_months: PatchField<i32>,
    #[serde(default)]
    pub is_required: Option<bool>,
    #[serde(default)]
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReorderDocumentTypesRequest {
    pub ids: Vec<Uuid>,
}
