use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

use super::{LateDocumentFileInfo, LateDocumentPair, LateDocumentTypeRow};
use crate::shared::enums::{AdmissionDocumentStatus, AdmissionStatus};

#[derive(Debug, FromRow)]
pub(super) struct TypeDbRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub late_due_months: Option<i32>,
}

#[derive(Debug, FromRow)]
pub(super) struct AppDbRow {
    pub id: Uuid,
    pub registration_number: String,
    pub full_name: String,
    pub status: String,
    pub target_grade_level: Option<i32>,
    pub wave_id: Uuid,
    pub wave_name: String,
}

#[derive(Debug, FromRow)]
pub(super) struct DocDbRow {
    pub id: Uuid,
    pub application_id: Uuid,
    pub document_type_id: Uuid,
    pub file_id: Uuid,
    pub original_name: String,
    pub mime_type: String,
    pub status: String,
    pub note: Option<String>,
}

pub(super) fn to_doc_info(row: DocDbRow) -> Result<LateDocumentFileInfo, AppError> {
    let status = row
        .status
        .parse::<AdmissionDocumentStatus>()
        .map_err(|e| AppError::internal(e.to_string()))?;
    Ok(LateDocumentFileInfo {
        id: row.id,
        file_id: row.file_id,
        file_name: row.original_name,
        file_mime_type: row.mime_type,
        status,
        note: row.note,
    })
}

pub(super) fn to_pair(
    app: &AppDbRow,
    app_status: AdmissionStatus,
    doc_type: &LateDocumentTypeRow,
    doc: Option<LateDocumentFileInfo>,
) -> LateDocumentPair {
    LateDocumentPair {
        application_id: app.id,
        registration_number: app.registration_number.clone(),
        applicant_name: app.full_name.clone(),
        application_status: app_status,
        wave_id: app.wave_id,
        wave_name: app.wave_name.clone(),
        grade_level: app.target_grade_level,
        document_type: doc_type.clone(),
        document: doc,
    }
}
