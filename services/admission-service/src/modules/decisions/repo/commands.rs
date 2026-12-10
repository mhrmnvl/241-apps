use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::{CancelAcceptanceOutcome, CancelRejectionOutcome};
use crate::modules::notifications::create_notification_in_tx;
use crate::shared::enums::{AdmissionNotificationType, AdmissionStatus};

pub(in crate::modules::decisions) async fn cancel_acceptance(
    pool: &PgPool,
    application_id: Uuid,
    reason: &str,
) -> Result<CancelAcceptanceOutcome, AppError> {
    let mut tx = pool.begin().await?;
    let raw: Option<String> = sqlx::query_scalar(
        "SELECT status FROM admission_applications WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(application_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(status_str) = raw else {
        return Ok(CancelAcceptanceOutcome::NotFound);
    };
    let status = status_str
        .parse::<AdmissionStatus>()
        .map_err(|e| AppError::internal(e.to_string()))?;
    if matches!(
        status,
        AdmissionStatus::Enrolling | AdmissionStatus::Enrolled
    ) {
        return Ok(CancelAcceptanceOutcome::AlreadyEnrollingOrEnrolled);
    }
    if status != AdmissionStatus::Accepted {
        return Ok(CancelAcceptanceOutcome::NotAccepted);
    }
    sqlx::query(
        "UPDATE admission_applications \
         SET status = 'VERIFIED', decided_by_id = NULL, decided_at = NULL, \
             decision_note = NULL, nis = NULL, updated_at = NOW() \
         WHERE id = $1",
    )
    .bind(application_id)
    .execute(&mut *tx)
    .await?;
    create_notification_in_tx(
        &mut tx,
        application_id,
        AdmissionNotificationType::StatusChange,
        "Keputusan penerimaan ditinjau ulang",
        &format!(
            "Panitia meninjau ulang keputusan penerimaan Anda dan akan menyampaikan keputusan berikutnya melalui akun ini. Catatan panitia: {reason}."
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(CancelAcceptanceOutcome::Cancelled)
}

pub(in crate::modules::decisions) async fn cancel_rejection(
    pool: &PgPool,
    application_id: Uuid,
    reason: &str,
) -> Result<CancelRejectionOutcome, AppError> {
    let mut tx = pool.begin().await?;
    let raw: Option<String> = sqlx::query_scalar(
        "SELECT status FROM admission_applications WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(application_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(status_str) = raw else {
        return Ok(CancelRejectionOutcome::NotFound);
    };
    if status_str != AdmissionStatus::Rejected.as_str() {
        return Ok(CancelRejectionOutcome::NotRejected);
    }
    sqlx::query(
        "UPDATE admission_applications \
         SET status = 'SUBMITTED', decided_by_id = NULL, decided_at = NULL, \
             decision_note = NULL, updated_at = NOW() \
         WHERE id = $1",
    )
    .bind(application_id)
    .execute(&mut *tx)
    .await?;
    create_notification_in_tx(
        &mut tx,
        application_id,
        AdmissionNotificationType::StatusChange,
        "Keputusan penolakan ditinjau ulang",
        &format!(
            "Panitia meninjau ulang keputusan penolakan pendaftaran Anda dan akan menyampaikan keputusan berikutnya melalui akun ini. Catatan panitia: {reason}."
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(CancelRejectionOutcome::Cancelled)
}
