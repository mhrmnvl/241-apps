use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{SaveDecisionInput, SaveDecisionOutcome};
use crate::modules::document_reviews::domain::dto::{
    ReviewDocumentDto, ReviewFileDto, SaveDocumentDecisionStatus,
};
use crate::shared::enums::{
    AdmissionDocumentRequirement, AdmissionDocumentStatus, AdmissionStatus,
};

#[derive(Debug, FromRow)]
struct DocTargetDbRow {
    id: Uuid,
    document_type_id: Uuid,
    requirement: String,
    file_id: Uuid,
    original_name: String,
    mime_type: String,
    storage_key: String,
}

async fn find_doc_target(
    tx: &mut Transaction<'_, Postgres>,
    application_id: Uuid,
    document_id: Uuid,
) -> Result<Option<DocTargetDbRow>, AppError> {
    let row = sqlx::query_as(
        "SELECT d.id, d.document_type_id, dt.requirement, \
                f.id AS file_id, f.original_name, f.mime_type, f.storage_key \
         FROM admission_documents d \
         JOIN admission_document_types dt ON dt.id = d.document_type_id \
         JOIN files f ON f.id = d.file_id \
         WHERE d.id = $1 AND d.application_id = $2 AND dt.is_active = true",
    )
    .bind(document_id)
    .bind(application_id)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(row)
}

fn build_saved_doc(
    target: DocTargetDbRow,
    status: AdmissionDocumentStatus,
    note: Option<String>,
    verified_at: Timestamp,
) -> ReviewDocumentDto {
    ReviewDocumentDto {
        id: target.id,
        document_type_id: target.document_type_id,
        status,
        note,
        verified_at: Some(verified_at),
        file: ReviewFileDto {
            id: target.file_id,
            original_name: target.original_name,
            mime_type: target.mime_type,
            storage_key: target.storage_key,
        },
    }
}

pub(in crate::modules::document_reviews) async fn save_decision(
    pool: &PgPool,
    input: &SaveDecisionInput,
) -> Result<SaveDecisionOutcome, AppError> {
    let mut tx = pool.begin().await?;
    let app_status: Option<String> = sqlx::query_scalar(
        "SELECT status FROM admission_applications WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(input.application_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(app_status_raw) = app_status else {
        return Ok(SaveDecisionOutcome::NotFound);
    };
    if app_status_raw != AdmissionStatus::Submitted.as_str() {
        return Ok(SaveDecisionOutcome::NotSubmitted);
    }
    let Some(target) = find_doc_target(&mut tx, input.application_id, input.document_id).await?
    else {
        return Ok(SaveDecisionOutcome::NotFound);
    };
    let req = target
        .requirement
        .parse::<AdmissionDocumentRequirement>()
        .map_err(|e| AppError::internal(e.to_string()))?;
    if req == AdmissionDocumentRequirement::Later {
        return Ok(SaveDecisionOutcome::LaterType);
    }
    let next_status = match input.status {
        SaveDocumentDecisionStatus::Approved => AdmissionDocumentStatus::Approved,
        SaveDocumentDecisionStatus::Rejected => AdmissionDocumentStatus::Rejected,
    };
    let verified_at: jiff_sqlx::Timestamp = sqlx::query_scalar(
        "UPDATE admission_documents \
         SET status = $2, note = $3, verified_by_id = $4, verified_at = now(), updated_at = now() \
         WHERE id = $1 RETURNING verified_at",
    )
    .bind(target.id)
    .bind(next_status.as_str())
    .bind(input.note.as_deref())
    .bind(input.admin_id)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(SaveDecisionOutcome::Saved(build_saved_doc(
        target,
        next_status,
        input.note.clone(),
        verified_at.to_jiff(),
    )))
}
