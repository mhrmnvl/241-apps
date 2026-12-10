use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::applicant::{AdmissionPaymentDto, load_payment_by_id};
use crate::modules::notifications::create_notification_in_tx;
use crate::modules::payments::domain::rules::can_cancel_payment_verification;
use crate::shared::enums::{AdmissionNotificationType, AdmissionPaymentStatus, AdmissionStatus};

#[derive(Debug, Clone)]
pub(in crate::modules::payments) struct PaymentSummary {
    pub id: Uuid,
    pub status: AdmissionPaymentStatus,
    pub proof_file_id: Option<Uuid>,
}

#[derive(Debug, FromRow)]
struct PaymentSummaryRow {
    id: Uuid,
    status: String,
    proof_file_id: Option<Uuid>,
}

#[derive(Debug)]
pub(in crate::modules::payments) enum RejectOutcome {
    NotFound,
    AlreadyVerified,
    InvalidStatus,
    Rejected(Box<AdmissionPaymentDto>),
}

#[derive(Debug)]
pub(in crate::modules::payments) enum CancelOutcome {
    NotFound,
    NotVerified,
    Decided,
    Cancelled {
        payment: Box<AdmissionPaymentDto>,
        reopened: bool,
    },
}

pub(in crate::modules::payments) async fn find_payment_summary(
    pool: &PgPool,
    application_id: Uuid,
) -> Result<Option<PaymentSummary>, AppError> {
    let row: Option<PaymentSummaryRow> = sqlx::query_as(
        "SELECT p.id, p.status, p.proof_file_id \
         FROM admission_payments p \
         JOIN admission_applications a ON a.id = p.application_id \
         WHERE p.application_id = $1 AND a.deleted_at IS NULL",
    )
    .bind(application_id)
    .fetch_optional(pool)
    .await?;
    row.map(|r| {
        let status = r
            .status
            .parse::<AdmissionPaymentStatus>()
            .map_err(|e| AppError::internal(e.to_string()))?;
        Ok(PaymentSummary {
            id: r.id,
            status,
            proof_file_id: r.proof_file_id,
        })
    })
    .transpose()
}

pub(in crate::modules::payments) async fn reject_payment(
    pool: &PgPool,
    application_id: Uuid,
    payment_id: Uuid,
    note: &str,
    admin_id: Uuid,
) -> Result<RejectOutcome, AppError> {
    let mut tx = pool.begin().await?;
    let Some((_, pay_status)) = fetch_cancel_statuses(&mut tx, application_id, payment_id).await?
    else {
        return Ok(RejectOutcome::NotFound);
    };
    if pay_status == AdmissionPaymentStatus::Verified {
        return Ok(RejectOutcome::AlreadyVerified);
    }
    if pay_status != AdmissionPaymentStatus::Pending {
        return Ok(RejectOutcome::InvalidStatus);
    }
    sqlx::query(
        "UPDATE admission_payments \
         SET status = 'REJECTED', note = $2, verified_by_id = $3, verified_at = NOW(), updated_at = NOW() \
         WHERE id = $1",
    )
    .bind(payment_id)
    .bind(note)
    .bind(admin_id)
    .execute(&mut *tx)
    .await?;
    let payment = load_payment_by_id(&mut *tx, payment_id).await?;
    tx.commit().await?;
    Ok(RejectOutcome::Rejected(Box::new(payment)))
}

async fn fetch_cancel_statuses(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    application_id: Uuid,
    payment_id: Uuid,
) -> Result<Option<(AdmissionStatus, AdmissionPaymentStatus)>, AppError> {
    let app_status_raw: Option<String> = sqlx::query_scalar(
        "SELECT status FROM admission_applications WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(application_id)
    .fetch_optional(&mut **tx)
    .await?;
    let Some(app_status_raw) = app_status_raw else {
        return Ok(None);
    };
    let app_status = app_status_raw
        .parse::<AdmissionStatus>()
        .map_err(|e| AppError::internal(e.to_string()))?;

    let pay_status_raw: Option<String> = sqlx::query_scalar(
        "SELECT status FROM admission_payments WHERE id = $1 AND application_id = $2 FOR UPDATE",
    )
    .bind(payment_id)
    .bind(application_id)
    .fetch_optional(&mut **tx)
    .await?;
    let Some(pay_status_raw) = pay_status_raw else {
        return Ok(None);
    };
    let pay_status = pay_status_raw
        .parse::<AdmissionPaymentStatus>()
        .map_err(|e| AppError::internal(e.to_string()))?;
    Ok(Some((app_status, pay_status)))
}

pub(in crate::modules::payments) async fn cancel_verification(
    pool: &PgPool,
    application_id: Uuid,
    payment_id: Uuid,
    note: &str,
) -> Result<CancelOutcome, AppError> {
    let mut tx = pool.begin().await?;
    let Some((app_status, pay_status)) =
        fetch_cancel_statuses(&mut tx, application_id, payment_id).await?
    else {
        return Ok(CancelOutcome::NotFound);
    };

    if pay_status != AdmissionPaymentStatus::Verified {
        return Ok(CancelOutcome::NotVerified);
    }
    if !can_cancel_payment_verification(app_status) {
        return Ok(CancelOutcome::Decided);
    }

    sqlx::query(
        "UPDATE admission_payments \
         SET status = 'PENDING', note = $2, verified_by_id = NULL, verified_at = NULL, updated_at = NOW() \
         WHERE id = $1",
    )
    .bind(payment_id)
    .bind(note)
    .execute(&mut *tx)
    .await?;

    let reopened = app_status == AdmissionStatus::Verified;
    if reopened {
        sqlx::query(
            "UPDATE admission_applications \
             SET status = 'SUBMITTED', verified_by_id = NULL, verified_at = NULL, updated_at = NOW() \
             WHERE id = $1",
        )
        .bind(application_id)
        .execute(&mut *tx)
        .await?;
    }

    let payment = load_payment_by_id(&mut *tx, payment_id).await?;
    create_notification_in_tx(
        &mut tx,
        application_id,
        AdmissionNotificationType::Payment,
        "Verifikasi pembayaran dibatalkan",
        &format!(
            "Verifikasi pembayaran Anda dibatalkan panitia. Catatan: {note}. Panitia akan memeriksa kembali."
        ),
    )
    .await?;
    tx.commit().await?;
    Ok(CancelOutcome::Cancelled {
        payment: Box::new(payment),
        reopened,
    })
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn seed_case(
        pool: &PgPool,
        app_status: &str,
        pay_status: &str,
    ) -> Result<(Uuid, Uuid), sqlx::Error> {
        let wave_id = Uuid::new_v4();
        let app_id = Uuid::new_v4();
        let pay_id = Uuid::new_v4();
        let start = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap_or(NaiveDate::MIN);
        let end = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap_or(NaiveDate::MIN);
        sqlx::query(
            "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee) \
             VALUES ($1, 'Gel', $2, $3, $4, $5, 10, 100000)",
        )
        .bind(wave_id)
        .bind(format!("C{}", &wave_id.to_string()[..8]))
        .bind(Uuid::new_v4())
        .bind(start)
        .bind(end)
        .execute(pool)
        .await?;
        sqlx::query(
            "INSERT INTO admission_applications (id, user_id, wave_id, registration_number, full_name, status, verified_by_id, verified_at) \
             VALUES ($1, $2, $3, $4, 'Santri', $5, $6, NOW())",
        )
        .bind(app_id)
        .bind(Uuid::new_v4())
        .bind(wave_id)
        .bind(format!("REG-{}", &app_id.to_string()[..8]))
        .bind(app_status)
        .bind(Uuid::new_v4())
        .execute(pool)
        .await?;
        sqlx::query(
            "INSERT INTO admission_payments (id, application_id, amount, status, verified_by_id, verified_at) \
             VALUES ($1, $2, 100000, $3, $4, NOW())",
        )
        .bind(pay_id)
        .bind(app_id)
        .bind(pay_status)
        .bind(Uuid::new_v4())
        .execute(pool)
        .await?;
        Ok((app_id, pay_id))
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn cancel_verification_reopens_verified_and_blocks_decided(pool: PgPool) -> TestResult {
        let (app_ver, pay_ver) = seed_case(&pool, "VERIFIED", "VERIFIED").await?;
        let out = cancel_verification(&pool, app_ver, pay_ver, "Salah nominal").await?;
        match out {
            CancelOutcome::Cancelled { payment, reopened } => {
                assert!(reopened);
                assert_eq!(payment.status, AdmissionPaymentStatus::Pending);
                assert_eq!(payment.note.as_deref(), Some("Salah nominal"));
                assert_eq!(payment.verified_by_id, None);
                assert_eq!(payment.verified_at, None);
            }
            other => return Err(format!("unexpected outcome: {other:?}").into()),
        }
        let (status, ver_at): (String, Option<chrono::DateTime<chrono::Utc>>) =
            sqlx::query_as("SELECT status, verified_at FROM admission_applications WHERE id = $1")
                .bind(app_ver)
                .fetch_one(&pool)
                .await?;
        assert_eq!(status, "SUBMITTED");
        assert!(ver_at.is_none());

        for decided in ["ACCEPTED", "ENROLLING", "REJECTED", "ENROLLED"] {
            let (aid, pid) = seed_case(&pool, decided, "VERIFIED").await?;
            let res = cancel_verification(&pool, aid, pid, "Tolak").await?;
            assert!(matches!(res, CancelOutcome::Decided));
        }

        let (app_pend, pay_pend) = seed_case(&pool, "SUBMITTED", "PENDING").await?;
        assert!(matches!(
            cancel_verification(&pool, app_pend, pay_pend, "Tolak").await?,
            CancelOutcome::NotVerified
        ));
        Ok(())
    }
}
