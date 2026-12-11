use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::document_reviews::domain::policies::format_revision_note;
use crate::modules::notifications::create_notification_in_tx;
use crate::shared::enums::{AdmissionNotificationType, AdmissionStatus};

const APPROVAL_NOTICE_TITLE: &str = "Berkas disetujui";
const APPROVAL_NOTICE_MESSAGE: &str = "Seluruh berkas Anda telah diperiksa dan disetujui panitia.";

async fn is_ready_for_approval_notice(
    tx: &mut Transaction<'_, Postgres>,
    application_id: Uuid,
    submitted_at: Option<Timestamp>,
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
    .bind((submitted_at).map(jiff_sqlx::Timestamp::from))
    .fetch_one(&mut **tx)
    .await?;
    Ok(!bad)
}

pub(in crate::modules::document_reviews) async fn record_approval(
    pool: &PgPool,
    application_id: Uuid,
) -> Result<bool, AppError> {
    let mut tx = pool.begin().await?;
    let app: Option<(String, Option<jiff_sqlx::Timestamp>)> = sqlx::query_as(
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
    if !is_ready_for_approval_notice(
        &mut tx,
        application_id,
        submitted_at.map(jiff_sqlx::Timestamp::to_jiff),
    )
    .await?
    {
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
    data_note: Option<&str>,
) -> Result<bool, AppError> {
    let mut tx = pool.begin().await?;
    let status_raw: Option<String> = sqlx::query_scalar(
        "SELECT status FROM admission_applications WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(application_id)
    .fetch_optional(&mut *tx)
    .await?;
    if status_raw.as_deref() != Some(AdmissionStatus::Submitted.as_str()) {
        return Ok(false);
    }

    let rejected: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT dt.name, d.note \
         FROM admission_documents d \
         JOIN admission_document_types dt ON dt.id = d.document_type_id \
         WHERE d.application_id = $1 AND d.status = 'REJECTED' \
           AND dt.is_active = true AND dt.requirement <> 'LATER' \
         ORDER BY dt.sort_order ASC, dt.name ASC, dt.id ASC",
    )
    .bind(application_id)
    .fetch_all(&mut *tx)
    .await?;

    let Some(revision_note) = format_revision_note(&rejected, data_note) else {
        return Ok(false);
    };

    sqlx::query(
        "UPDATE admission_applications \
         SET status = 'REVISION_NEEDED', revision_note = $2, updated_at = NOW() \
         WHERE id = $1",
    )
    .bind(application_id)
    .bind(&revision_note)
    .execute(&mut *tx)
    .await?;
    create_notification_in_tx(
        &mut tx,
        application_id,
        AdmissionNotificationType::StatusChange,
        "Formulir perlu diperbaiki",
        &format!(
            "Panitia mengembalikan formulir Anda untuk diperbaiki.\n{revision_note}\nSetelah diperbaiki, kirim kembali formulir Anda."
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(true)
}
