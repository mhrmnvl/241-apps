use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::domain::ReadinessDocument;
use crate::shared::enums::{AdmissionDocumentStatus, AdmissionPaymentStatus, AdmissionStatus};

#[derive(Debug, Clone)]
pub(super) struct VerificationSnapshot {
    pub status: AdmissionStatus,
    pub documents: Vec<ReadinessDocument>,
    pub payment_status: Option<AdmissionPaymentStatus>,
}

pub(super) async fn find_required_type_ids(pool: &PgPool) -> Result<Vec<Uuid>, AppError> {
    let ids = sqlx::query_scalar(
        "SELECT id FROM admission_document_types \
         WHERE is_active = true AND requirement = 'REQUIRED' \
         ORDER BY sort_order ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(ids)
}

pub(super) async fn find_snapshot(
    pool: &PgPool,
    application_id: Uuid,
) -> Result<Option<VerificationSnapshot>, AppError> {
    let status_raw: Option<String> = sqlx::query_scalar(
        "SELECT status FROM admission_applications WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(application_id)
    .fetch_optional(pool)
    .await?;
    let Some(status_raw) = status_raw else {
        return Ok(None);
    };
    let status = status_raw
        .parse::<AdmissionStatus>()
        .map_err(|err| AppError::internal(err.to_string()))?;

    let doc_rows: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT document_type_id, status FROM admission_documents WHERE application_id = $1",
    )
    .bind(application_id)
    .fetch_all(pool)
    .await?;
    let documents = doc_rows
        .into_iter()
        .map(|(document_type_id, doc_status)| {
            let parsed = doc_status
                .parse::<AdmissionDocumentStatus>()
                .map_err(|err| AppError::internal(err.to_string()))?;
            Ok(ReadinessDocument {
                document_type_id,
                status: parsed,
            })
        })
        .collect::<Result<Vec<_>, AppError>>()?;

    let pay_raw: Option<String> =
        sqlx::query_scalar("SELECT status FROM admission_payments WHERE application_id = $1")
            .bind(application_id)
            .fetch_optional(pool)
            .await?;
    let payment_status = pay_raw
        .map(|raw| {
            raw.parse::<AdmissionPaymentStatus>()
                .map_err(|err| AppError::internal(err.to_string()))
        })
        .transpose()?;

    Ok(Some(VerificationSnapshot {
        status,
        documents,
        payment_status,
    }))
}

pub(super) async fn mark_verified(
    pool: &PgPool,
    application_id: Uuid,
    verified_by_id: Option<Uuid>,
    required_type_ids: &[Uuid],
) -> Result<bool, AppError> {
    let mut tx = pool.begin().await?;
    let locked: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM admission_applications WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(application_id)
    .fetch_optional(&mut *tx)
    .await?;
    if locked.is_none() {
        tx.commit().await?;
        return Ok(false);
    }

    let result = sqlx::query(
        "UPDATE admission_applications \
         SET status = 'VERIFIED', verified_by_id = $2, verified_at = NOW(), updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL AND status = 'SUBMITTED' \
           AND EXISTS ( \
             SELECT 1 FROM admission_payments p \
             WHERE p.application_id = $1 AND p.status = 'VERIFIED' \
           ) \
           AND NOT EXISTS ( \
             SELECT 1 FROM unnest($3::uuid[]) AS req(type_id) \
             WHERE NOT EXISTS ( \
               SELECT 1 FROM admission_documents d \
               WHERE d.application_id = $1 \
                 AND d.document_type_id = req.type_id \
                 AND d.status = 'APPROVED' \
             ) \
           )",
    )
    .bind(application_id)
    .bind(verified_by_id)
    .bind(required_type_ids)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(result.rows_affected() == 1)
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[sqlx::test(migrations = "./migrations")]
    async fn mark_verified_is_single_winner_under_concurrent_row_locks(pool: PgPool) -> TestResult {
        let ay_id = Uuid::new_v4();
        let wave_id = Uuid::new_v4();
        let app_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let file_id = Uuid::new_v4();
        let start = NaiveDate::from_ymd_opt(2026, 1, 1).ok_or("date")?;
        let end = NaiveDate::from_ymd_opt(2026, 12, 31).ok_or("date")?;

        sqlx::query(
            "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee) \
             VALUES ($1, 'Gel 1', 'VER1', $2, $3, $4, 10, 100000)",
        )
        .bind(wave_id)
        .bind(ay_id)
        .bind(start)
        .bind(end)
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO admission_applications (id, user_id, wave_id, registration_number, full_name, status) \
             VALUES ($1, $2, $3, 'VER1-0001', 'Santri', 'SUBMITTED')",
        )
        .bind(app_id)
        .bind(user_id)
        .bind(wave_id)
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO admission_payments (application_id, amount, status) VALUES ($1, 100000, 'VERIFIED')",
        )
        .bind(app_id)
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO files (id, application_id, filename, original_name, mime_type, size_bytes, storage_key) \
             VALUES ($1, $2, 'a.pdf', 'a.pdf', 'application/pdf', 10, 'admission/documents/a.pdf')",
        )
        .bind(file_id)
        .bind(app_id)
        .execute(&pool)
        .await?;

        let required_ids = find_required_type_ids(&pool).await?;
        for req_id in &required_ids {
            sqlx::query(
                "INSERT INTO admission_documents (application_id, document_type_id, file_id, status) \
                 VALUES ($1, $2, $3, 'APPROVED')",
            )
            .bind(app_id)
            .bind(req_id)
            .bind(file_id)
            .execute(&pool)
            .await?;
        }

        let admin1 = Uuid::new_v4();
        let admin2 = Uuid::new_v4();
        let (r1, r2) = tokio::join!(
            mark_verified(&pool, app_id, Some(admin1), &required_ids),
            mark_verified(&pool, app_id, Some(admin2), &required_ids)
        );
        let won1 = r1?;
        let won2 = r2?;
        assert_ne!(won1, won2);
        assert!(won1 || won2);

        let status: String =
            sqlx::query_scalar("SELECT status FROM admission_applications WHERE id = $1")
                .bind(app_id)
                .fetch_one(&pool)
                .await?;
        assert_eq!(status, "VERIFIED");
        Ok(())
    }
}
