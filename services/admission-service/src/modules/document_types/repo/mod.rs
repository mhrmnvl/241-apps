pub(super) mod reader;
pub(super) mod writer;

use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

pub use reader::{
    find_active_by_code, list_active_document_types, list_document_types_for_review,
    list_required_active_type_ids,
};

use super::domain::DocumentTypeRow;
use crate::shared::enums::AdmissionDocumentRequirement;

pub(super) const BASE_SELECT: &str = "SELECT dt.id, dt.code, dt.name, dt.is_required, dt.requirement, dt.late_due_months, dt.is_active, dt.sort_order, COUNT(d.id)::bigint AS document_count FROM admission_document_types dt LEFT JOIN admission_documents d ON d.document_type_id = dt.id";

#[derive(Debug, FromRow)]
pub(super) struct DocumentTypeDbRow {
    id: Uuid,
    code: String,
    name: String,
    is_required: bool,
    requirement: String,
    late_due_months: Option<i32>,
    is_active: bool,
    sort_order: i32,
    document_count: i64,
}

impl TryFrom<DocumentTypeDbRow> for DocumentTypeRow {
    type Error = AppError;

    fn try_from(row: DocumentTypeDbRow) -> Result<Self, Self::Error> {
        let requirement = row
            .requirement
            .parse::<AdmissionDocumentRequirement>()
            .map_err(|err| AppError::internal(err.to_string()))?;
        Ok(Self {
            id: row.id,
            code: row.code,
            name: row.name,
            is_required: row.is_required,
            requirement,
            late_due_months: row.late_due_months,
            is_active: row.is_active,
            sort_order: row.sort_order,
            document_count: row.document_count,
        })
    }
}
