use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::document_reviews::domain::dto::{
    DocumentReviewDto, ReviewDocumentDto, ReviewDocumentSlotDto, ReviewFileDto,
};
use crate::shared::enums::{AdmissionDocumentStatus, AdmissionPaymentStatus, AdmissionStatus};

#[derive(Debug, FromRow)]
struct ContextAppDbRow {
    id: Uuid,
    registration_number: String,
    full_name: String,
    wave_name: String,
    status: String,
    revision_note: Option<String>,
    submitted_at: Option<jiff_sqlx::Timestamp>,
    payment_status: Option<String>,
}

#[derive(Debug, FromRow)]
struct SlotTypeDbRow {
    id: Uuid,
    code: String,
    name: String,
    is_required: bool,
}

#[derive(Debug, FromRow)]
struct ContextDocDbRow {
    id: Uuid,
    document_type_id: Uuid,
    status: String,
    note: Option<String>,
    verified_at: Option<jiff_sqlx::Timestamp>,
    file_id: Uuid,
    original_name: String,
    mime_type: String,
    storage_key: String,
}

async fn load_doc_map(
    pool: &PgPool,
    application_id: Uuid,
) -> Result<HashMap<Uuid, ReviewDocumentDto>, AppError> {
    let docs: Vec<ContextDocDbRow> = sqlx::query_as(
        "SELECT d.id, d.document_type_id, d.status, d.note, d.verified_at, \
                f.id AS file_id, f.original_name, f.mime_type, f.storage_key \
         FROM admission_documents d \
         JOIN files f ON f.id = d.file_id \
         WHERE d.application_id = $1",
    )
    .bind(application_id)
    .fetch_all(pool)
    .await?;
    let mut map = HashMap::with_capacity(docs.len());
    for d in docs {
        let doc_status = d
            .status
            .parse::<AdmissionDocumentStatus>()
            .map_err(|e| AppError::internal(e.to_string()))?;
        map.insert(
            d.document_type_id,
            ReviewDocumentDto {
                id: d.id,
                document_type_id: d.document_type_id,
                status: doc_status,
                note: d.note,
                verified_at: d.verified_at.map(jiff_sqlx::Timestamp::to_jiff),
                file: ReviewFileDto {
                    id: d.file_id,
                    original_name: d.original_name,
                    mime_type: d.mime_type,
                    storage_key: d.storage_key,
                },
            },
        );
    }
    Ok(map)
}

fn parse_context_statuses(
    status_raw: &str,
    payment_raw: Option<&str>,
) -> Result<(AdmissionStatus, Option<AdmissionPaymentStatus>), AppError> {
    let status = status_raw
        .parse::<AdmissionStatus>()
        .map_err(|e| AppError::internal(e.to_string()))?;
    let payment_status = payment_raw
        .map(|s| {
            s.parse::<AdmissionPaymentStatus>()
                .map_err(|e| AppError::internal(e.to_string()))
        })
        .transpose()?;
    Ok((status, payment_status))
}

pub(in crate::modules::document_reviews) async fn find_context(
    pool: &PgPool,
    application_id: Uuid,
) -> Result<Option<DocumentReviewDto>, AppError> {
    let app: Option<ContextAppDbRow> = sqlx::query_as(
        "SELECT a.id, a.registration_number, a.full_name, w.name AS wave_name, a.status, \
                a.revision_note, a.submitted_at, p.status AS payment_status \
         FROM admission_applications a \
         JOIN admission_waves w ON w.id = a.wave_id \
         LEFT JOIN admission_payments p ON p.application_id = a.id \
         WHERE a.id = $1 AND a.deleted_at IS NULL",
    )
    .bind(application_id)
    .fetch_optional(pool)
    .await?;
    let Some(app) = app else {
        return Ok(None);
    };
    let (status, payment_status) =
        parse_context_statuses(&app.status, app.payment_status.as_deref())?;
    let types: Vec<SlotTypeDbRow> = sqlx::query_as(
        "SELECT id, code, name, is_required FROM admission_document_types \
         WHERE is_active = true AND requirement <> 'LATER' \
         ORDER BY sort_order ASC, name ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    let mut doc_map = load_doc_map(pool, application_id).await?;
    let slots = types
        .into_iter()
        .map(|t| ReviewDocumentSlotDto {
            document_type_id: t.id,
            code: t.code,
            name: t.name,
            is_required: t.is_required,
            document: doc_map.remove(&t.id),
        })
        .collect();
    Ok(Some(DocumentReviewDto {
        application_id: app.id,
        registration_number: app.registration_number,
        applicant_name: app.full_name,
        wave_name: app.wave_name,
        status,
        revision_note: app.revision_note,
        submitted_at: app.submitted_at.map(jiff_sqlx::Timestamp::to_jiff),
        payment_status,
        read_only: status != AdmissionStatus::Submitted,
        slots,
    }))
}
