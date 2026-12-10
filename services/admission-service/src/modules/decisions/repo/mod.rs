mod commands;
mod queries;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::shared::enums::{AdmissionDocumentStatus, AdmissionPaymentStatus, AdmissionStatus};

pub(in crate::modules::decisions) use commands::{cancel_acceptance, cancel_rejection};
pub(in crate::modules::decisions) use queries::find_queue;

#[derive(Debug, Clone)]
pub(in crate::modules::decisions) struct DecisionQueueRecord {
    pub application_id: Uuid,
    pub registration_number: String,
    pub applicant_name: String,
    pub wave_name: String,
    pub status: AdmissionStatus,
    pub submitted_at: Option<DateTime<Utc>>,
    pub verified_at: Option<DateTime<Utc>>,
    pub decided_at: Option<DateTime<Utc>>,
    pub decision_note: Option<String>,
    pub payment_status: Option<AdmissionPaymentStatus>,
    pub documents: Vec<(Uuid, AdmissionDocumentStatus)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::modules::decisions) enum CancelAcceptanceOutcome {
    NotFound,
    AlreadyEnrollingOrEnrolled,
    NotAccepted,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::modules::decisions) enum CancelRejectionOutcome {
    NotFound,
    NotRejected,
    Cancelled,
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;
    use crate::modules::decisions::domain::DecisionTab;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn seed_wave(pool: &PgPool) -> Result<Uuid, sqlx::Error> {
        let wave_id = Uuid::new_v4();
        let start = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap_or(NaiveDate::MIN);
        let end = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap_or(NaiveDate::MIN);
        sqlx::query(
            "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee) \
             VALUES ($1, 'Gel 1', $2, $3, $4, $5, 10, 100000)",
        )
        .bind(wave_id)
        .bind(format!("DC{}", &wave_id.to_string()[..6]))
        .bind(Uuid::new_v4())
        .bind(start)
        .bind(end)
        .execute(pool)
        .await?;
        Ok(wave_id)
    }

    async fn seed_app(
        pool: &PgPool,
        wave_id: Uuid,
        reg: &str,
        status: &str,
        nis: Option<&str>,
    ) -> Result<Uuid, sqlx::Error> {
        let app_id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO admission_applications \
                (id, user_id, wave_id, registration_number, full_name, status, nis, verified_at, decided_at, decision_note) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, NOW(), NOW(), 'catatan')",
        )
        .bind(app_id)
        .bind(Uuid::new_v4())
        .bind(wave_id)
        .bind(reg)
        .bind(format!("Santri {reg}"))
        .bind(status)
        .bind(nis)
        .execute(pool)
        .await?;
        Ok(app_id)
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn find_queue_partitions_tabs_and_counts(pool: PgPool) -> TestResult {
        let wave_id = seed_wave(&pool).await?;
        let _draft = seed_app(&pool, wave_id, "DC-0", "DRAFT", None).await?;
        let ver = seed_app(&pool, wave_id, "DC-1", "VERIFIED", None).await?;
        let _acc = seed_app(&pool, wave_id, "DC-2", "ACCEPTED", None).await?;
        let _enr = seed_app(&pool, wave_id, "DC-3", "ENROLLED", Some("262707001")).await?;
        let rej = seed_app(&pool, wave_id, "DC-4", "REJECTED", None).await?;

        let (rows, total, counts, _) =
            find_queue(&pool, DecisionTab::Waiting, None, None, 20, 0).await?;
        assert_eq!(total, 1);
        assert_eq!(rows[0].application_id, ver);
        assert_eq!(counts.waiting, 1);
        assert_eq!(counts.accepted, 2);
        assert_eq!(counts.rejected, 1);

        let (rej_rows, _, _, _) = find_queue(
            &pool,
            DecisionTab::Rejected,
            Some("DC-4"),
            Some(wave_id),
            20,
            0,
        )
        .await?;
        assert_eq!(rej_rows.len(), 1);
        assert_eq!(rej_rows[0].application_id, rej);
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn cancel_acceptance_clears_nis_and_cancel_rejection_reverts_to_submitted(
        pool: PgPool,
    ) -> TestResult {
        let wave_id = seed_wave(&pool).await?;
        let acc = seed_app(&pool, wave_id, "DC-10", "ACCEPTED", Some("262707010")).await?;
        let enr = seed_app(&pool, wave_id, "DC-11", "ENROLLING", Some("262707011")).await?;
        let rej = seed_app(&pool, wave_id, "DC-12", "REJECTED", None).await?;

        assert_eq!(
            cancel_acceptance(&pool, enr, "Alasan").await?,
            CancelAcceptanceOutcome::AlreadyEnrollingOrEnrolled
        );
        assert_eq!(
            cancel_acceptance(&pool, acc, "Alasan").await?,
            CancelAcceptanceOutcome::Cancelled
        );
        let (acc_status, acc_nis, acc_note): (String, Option<String>, Option<String>) =
            sqlx::query_as(
                "SELECT status, nis, decision_note FROM admission_applications WHERE id = $1",
            )
            .bind(acc)
            .fetch_one(&pool)
            .await?;
        assert_eq!(acc_status, "VERIFIED");
        assert_eq!(acc_nis, None);
        assert_eq!(acc_note, None);

        assert_eq!(
            cancel_rejection(&pool, rej, "Alasan").await?,
            CancelRejectionOutcome::Cancelled
        );
        let (rej_status, rej_note): (String, Option<String>) = sqlx::query_as(
            "SELECT status, decision_note FROM admission_applications WHERE id = $1",
        )
        .bind(rej)
        .fetch_one(&pool)
        .await?;
        assert_eq!(rej_status, "SUBMITTED");
        assert_eq!(rej_note, None);
        Ok(())
    }
}
