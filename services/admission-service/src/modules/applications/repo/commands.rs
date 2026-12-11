use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::applicant::{AdmissionDocumentDto, load_document_by_id};
use crate::modules::notifications::create_notification_in_tx;
use crate::shared::enums::{
    AdmissionDocumentRequirement, AdmissionDocumentStatus, AdmissionNotificationType,
    AdmissionStatus, assert_transition,
};

#[derive(Debug, FromRow)]
struct DocVerifyTargetRow {
    id: Uuid,
    requirement: String,
    doc_type_name: String,
}

fn doc_verify_notice(
    doc_name: &str,
    status: AdmissionDocumentStatus,
    note: Option<&str>,
) -> (String, String) {
    if status == AdmissionDocumentStatus::Approved {
        (
            format!("Berkas {doc_name} disetujui"),
            format!("Berkas {doc_name} Anda telah diperiksa dan disetujui panitia."),
        )
    } else {
        let reason = note.unwrap_or("");
        (
            format!("Berkas {doc_name} perlu diunggah ulang"),
            format!(
                "Berkas {doc_name} belum dapat kami terima. Catatan panitia: {reason}. Silakan unggah ulang berkas yang sesuai."
            ),
        )
    }
}

async fn lock_active_application_for_doc(
    tx: &mut Transaction<'_, Postgres>,
    application_id: Uuid,
) -> Result<(), AppError> {
    let locked: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM admission_applications WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(application_id)
    .fetch_optional(&mut **tx)
    .await?;
    if locked.is_none() {
        return Err(AppError::not_found("Berkas tidak ditemukan"));
    }
    Ok(())
}

pub(in crate::modules::applications) async fn verify_doc_tx(
    pool: &PgPool,
    application_id: Uuid,
    doc_id: Uuid,
    status: AdmissionDocumentStatus,
    note: Option<&str>,
    admin_id: Uuid,
) -> Result<AdmissionDocumentDto, AppError> {
    let mut tx = pool.begin().await?;
    lock_active_application_for_doc(&mut tx, application_id).await?;
    let target: Option<DocVerifyTargetRow> = sqlx::query_as(
        "SELECT d.id, dt.requirement, dt.name AS doc_type_name \
         FROM admission_documents d \
         JOIN admission_document_types dt ON dt.id = d.document_type_id \
         WHERE d.id = $1 AND d.application_id = $2 \
         FOR UPDATE OF d",
    )
    .bind(doc_id)
    .bind(application_id)
    .fetch_optional(&mut *tx)
    .await?;
    let target = target.ok_or_else(|| AppError::not_found("Berkas tidak ditemukan"))?;
    let requirement = target
        .requirement
        .parse::<AdmissionDocumentRequirement>()
        .map_err(|e| AppError::internal(e.to_string()))?;
    if requirement == AdmissionDocumentRequirement::Later {
        return Err(AppError::conflict(
            "LATE_DOCUMENT_SEPARATE",
            "Berkas susulan diperiksa lewat menu Berkas Susulan",
        ));
    }

    sqlx::query(
        "UPDATE admission_documents \
         SET status = $2, note = $3, verified_by_id = $4, verified_at = NOW(), updated_at = NOW() \
         WHERE id = $1",
    )
    .bind(target.id)
    .bind(status.as_str())
    .bind(note)
    .bind(admin_id)
    .execute(&mut *tx)
    .await?;

    let (title, message) = doc_verify_notice(&target.doc_type_name, status, note);
    create_notification_in_tx(
        &mut tx,
        application_id,
        AdmissionNotificationType::Document,
        &title,
        &message,
    )
    .await?;

    let updated = load_document_by_id(&mut *tx, target.id).await?;
    tx.commit().await?;
    Ok(updated)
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
    create_notification_in_tx(
        &mut tx,
        application_id,
        AdmissionNotificationType::StatusChange,
        "Formulir perlu diperbaiki",
        &format!(
            "Panitia mengembalikan formulir Anda untuk diperbaiki. Catatan panitia: {note}. Setelah diperbaiki, kirim kembali formulir Anda."
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
