use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::applicant::{AdmissionDocumentDto, load_document_by_id};
use crate::shared::enums::{
    AdmissionDocumentRequirement, AdmissionDocumentStatus, AdmissionStatus, assert_transition,
};

#[derive(Debug, Clone)]
pub(in crate::modules::applications) struct DocVerifyTarget {
    pub id: Uuid,
    pub requirement: AdmissionDocumentRequirement,
    pub doc_type_name: String,
}

#[derive(Debug, FromRow)]
struct DocVerifyTargetRow {
    id: Uuid,
    requirement: String,
    doc_type_name: String,
}

pub(in crate::modules::applications) async fn find_doc_for_verify(
    pool: &PgPool,
    application_id: Uuid,
    doc_id: Uuid,
) -> Result<Option<DocVerifyTarget>, AppError> {
    let row: Option<DocVerifyTargetRow> = sqlx::query_as(
        "SELECT d.id, dt.requirement, dt.name AS doc_type_name \
         FROM admission_documents d \
         JOIN admission_document_types dt ON dt.id = d.document_type_id \
         JOIN admission_applications a ON a.id = d.application_id \
         WHERE d.id = $1 AND d.application_id = $2 AND a.deleted_at IS NULL",
    )
    .bind(doc_id)
    .bind(application_id)
    .fetch_optional(pool)
    .await?;
    row.map(|r| {
        let requirement = r
            .requirement
            .parse::<AdmissionDocumentRequirement>()
            .map_err(|e| AppError::internal(e.to_string()))?;
        Ok(DocVerifyTarget {
            id: r.id,
            requirement,
            doc_type_name: r.doc_type_name,
        })
    })
    .transpose()
}

pub(in crate::modules::applications) async fn update_doc_verification(
    pool: &PgPool,
    doc_id: Uuid,
    status: AdmissionDocumentStatus,
    note: Option<&str>,
    admin_id: Uuid,
) -> Result<AdmissionDocumentDto, AppError> {
    sqlx::query(
        "UPDATE admission_documents \
         SET status = $2, note = $3, verified_by_id = $4, verified_at = NOW(), updated_at = NOW() \
         WHERE id = $1",
    )
    .bind(doc_id)
    .bind(status.as_str())
    .bind(note)
    .bind(admin_id)
    .execute(pool)
    .await?;
    load_document_by_id(pool, doc_id).await
}

pub(in crate::modules::applications) async fn set_revision_needed_tx(
    pool: &PgPool,
    application_id: Uuid,
    note: &str,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let raw: Option<String> = sqlx::query_scalar(
        "SELECT status FROM admission_applications WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(application_id)
    .fetch_optional(&mut *tx)
    .await?;
    let status_str =
        raw.ok_or_else(|| AppError::not_found("Formulir pendaftaran tidak ditemukan"))?;
    let status = status_str
        .parse::<AdmissionStatus>()
        .map_err(|e| AppError::internal(e.to_string()))?;
    assert_transition(status, AdmissionStatus::RevisionNeeded)?;

    sqlx::query(
        "UPDATE admission_applications \
         SET status = 'REVISION_NEEDED', revision_note = $2, updated_at = NOW() \
         WHERE id = $1",
    )
    .bind(application_id)
    .bind(note)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}
