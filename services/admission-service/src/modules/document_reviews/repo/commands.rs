use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{SaveDecisionInput, SaveDecisionOutcome};
use crate::modules::document_reviews::domain::dto::{
    ReviewDocumentDto, ReviewFileDto, SaveDocumentDecisionStatus,
};
use crate::modules::notifications::create_notification_in_tx;
use crate::shared::enums::{
    AdmissionDocumentRequirement, AdmissionDocumentStatus, AdmissionNotificationType,
    AdmissionStatus,
};

const APPROVAL_NOTICE_TITLE: &str = "Berkas disetujui";
const APPROVAL_NOTICE_MESSAGE: &str = "Seluruh berkas Anda telah diperiksa dan disetujui panitia.";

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
    verified_at: DateTime<Utc>,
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
    let verified_at: DateTime<Utc> = sqlx::query_scalar(
        "UPDATE admission_documents \
         SET status = $2, note = $3, verified_by_id = $4, verified_at = NOW(), updated_at = NOW() \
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
        verified_at,
    )))
}

async fn is_ready_for_approval_notice(
    tx: &mut Transaction<'_, Postgres>,
    application_id: Uuid,
    submitted_at: Option<DateTime<Utc>>,
) -> Result<bool, AppError> {
    let bad: bool = sqlx::query_scalar(
        "SELECT EXISTS(\
            SELECT 1 FROM admission_documents d \
            JOIN admission_document_types dt ON dt.id = d.document_type_id \
            WHERE d.application_id = $1 AND d.status = 'REJECTED' AND dt.requirement <> 'LATER'\
        ) OR EXISTS(\
            SELECT 1 FROM admission_document_types dt \
            WHERE dt.is_active = true AND dt.requirement = 'REQUIRED' \
              AND NOT EXISTS (\
                  SELECT 1 FROM admission_documents d \
                  WHERE d.application_id = $1 AND d.document_type_id = dt.id AND d.status = 'APPROVED'\
              )\
        ) OR EXISTS(\
            SELECT 1 FROM admission_notifications \
            WHERE application_id = $1 AND type = 'DOCUMENT' AND title = $2 \
              AND ($3::timestamptz IS NULL OR created_at >= $3)\
        )",
    )
    .bind(application_id)
    .bind(APPROVAL_NOTICE_TITLE)
    .bind(submitted_at)
    .fetch_one(&mut **tx)
    .await?;
    Ok(!bad)
}

pub(in crate::modules::document_reviews) async fn record_approval(
    pool: &PgPool,
    application_id: Uuid,
) -> Result<bool, AppError> {
    let mut tx = pool.begin().await?;
    let app: Option<(String, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT status, submitted_at FROM admission_applications \
         WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(application_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((status_raw, submitted_at)) = app else {
        return Ok(false);
    };
    if status_raw != AdmissionStatus::Submitted.as_str() {
        return Ok(false);
    }
    if !is_ready_for_approval_notice(&mut tx, application_id, submitted_at).await? {
        return Ok(false);
    }
    create_notification_in_tx(
        &mut tx,
        application_id,
        AdmissionNotificationType::Document,
        APPROVAL_NOTICE_TITLE,
        APPROVAL_NOTICE_MESSAGE,
    )
    .await?;
    tx.commit().await?;
    Ok(true)
}

pub(in crate::modules::document_reviews) async fn mark_revision_needed(
    pool: &PgPool,
    application_id: Uuid,
    note: &str,
) -> Result<bool, AppError> {
    let res = sqlx::query(
        "UPDATE admission_applications \
         SET status = 'REVISION_NEEDED', revision_note = $2, updated_at = NOW() \
         WHERE id = $1 AND status = 'SUBMITTED' AND deleted_at IS NULL",
    )
    .bind(application_id)
    .bind(note)
    .execute(pool)
    .await?;
    Ok(res.rows_affected() == 1)
}
