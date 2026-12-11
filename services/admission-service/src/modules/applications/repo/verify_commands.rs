use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::notifications::create_notification_in_tx;
use crate::modules::verification::{
    APPLICATION_VERIFIED_MESSAGE, APPLICATION_VERIFIED_TITLE, ReadinessDocument,
    unapproved_required_type_ids,
};
use crate::shared::enums::{
    AdmissionDocumentStatus, AdmissionNotificationType, AdmissionPaymentStatus, AdmissionStatus,
    assert_transition,
};

#[derive(Debug, FromRow)]
struct ReqDocTypeRow {
    id: Uuid,
    name: String,
}

async fn check_required_docs_approved(
    tx: &mut Transaction<'_, Postgres>,
    application_id: Uuid,
) -> Result<(), AppError> {
    let req_types: Vec<ReqDocTypeRow> = sqlx::query_as(
        "SELECT id, name FROM admission_document_types \
         WHERE is_active = true AND requirement = 'REQUIRED' \
         ORDER BY sort_order ASC, id ASC",
    )
    .fetch_all(&mut **tx)
    .await?;
    let doc_rows: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT document_type_id, status FROM admission_documents WHERE application_id = $1",
    )
    .bind(application_id)
    .fetch_all(&mut **tx)
    .await?;
    let docs: Vec<ReadinessDocument> = doc_rows
        .into_iter()
        .map(|(document_type_id, s)| {
            let status = s
                .parse::<AdmissionDocumentStatus>()
                .map_err(|e| AppError::internal(e.to_string()))?;
            Ok(ReadinessDocument {
                document_type_id,
                status,
            })
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    let req_ids: Vec<Uuid> = req_types.iter().map(|t| t.id).collect();
    let missing = unapproved_required_type_ids(&req_ids, &docs);
    if !missing.is_empty() {
        let names: Vec<&str> = req_types
            .iter()
            .filter(|t| missing.contains(&t.id))
            .map(|t| t.name.as_str())
            .collect();
        return Err(AppError::conflict(
            "DOCUMENTS_NOT_APPROVED",
            format!(
                "Semua berkas wajib harus disetujui terlebih dahulu: {}",
                names.join(", ")
            ),
        ));
    }
    Ok(())
}

async fn check_payment_verified(
    tx: &mut Transaction<'_, Postgres>,
    application_id: Uuid,
) -> Result<(), AppError> {
    let pay_raw: Option<String> =
        sqlx::query_scalar("SELECT status FROM admission_payments WHERE application_id = $1")
            .bind(application_id)
            .fetch_optional(&mut **tx)
            .await?;
    let pay_status = pay_raw
        .map(|s| {
            s.parse::<AdmissionPaymentStatus>()
                .map_err(|e| AppError::internal(e.to_string()))
        })
        .transpose()?;
    if pay_status != Some(AdmissionPaymentStatus::Verified) {
        return Err(AppError::conflict(
            "PAYMENT_NOT_VERIFIED",
            "Pembayaran harus diverifikasi terlebih dahulu",
        ));
    }
    Ok(())
}

pub(in crate::modules::applications) async fn set_verified_tx(
    pool: &PgPool,
    application_id: Uuid,
    admin_id: Uuid,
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
    assert_transition(status, AdmissionStatus::Verified)?;

    check_required_docs_approved(&mut tx, application_id).await?;
    check_payment_verified(&mut tx, application_id).await?;

    sqlx::query(
        "UPDATE admission_applications \
         SET status = 'VERIFIED', verified_by_id = $2, verified_at = NOW(), updated_at = NOW() \
         WHERE id = $1",
    )
    .bind(application_id)
    .bind(admin_id)
    .execute(&mut *tx)
    .await?;
    create_notification_in_tx(
        &mut tx,
        application_id,
        AdmissionNotificationType::StatusChange,
        APPLICATION_VERIFIED_TITLE,
        APPLICATION_VERIFIED_MESSAGE,
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
