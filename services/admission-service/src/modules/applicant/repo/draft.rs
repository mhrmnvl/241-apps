use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::models::{CreateDraftInput, CreatedApplication};
use crate::modules::notifications;
use crate::modules::waves::{WaveCapacity, count_filled_by_wave, is_wave_full};
use crate::shared::enums::{AdmissionNotificationType, AdmissionType};

async fn insert_payment_and_welcome_tx(
    tx: &mut Transaction<'_, Postgres>,
    app_id: Uuid,
    registration_fee: i64,
    registration_number: &str,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO admission_payments (application_id, amount, status) VALUES ($1, $2, 'UNPAID')",
    )
    .bind(app_id)
    .bind(registration_fee)
    .execute(&mut **tx)
    .await?;

    let message = format!(
        "Nomor pendaftaran Anda {registration_number}. Langkah berikutnya: lengkapi formulir, unggah berkas persyaratan, dan selesaikan pembayaran biaya pendaftaran."
    );
    notifications::create_notification_in_tx(
        tx,
        app_id,
        AdmissionNotificationType::General,
        "Akun pendaftaran berhasil dibuat",
        &message,
    )
    .await?;
    Ok(())
}

async fn insert_draft_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &CreateDraftInput,
) -> Result<CreatedApplication, AppError> {
    let wave_row: Option<(i32, i32)> = sqlx::query_as(
        "UPDATE admission_waves SET last_registration_seq = last_registration_seq + 1, updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL RETURNING quota, last_registration_seq",
    )
    .bind(input.wave_id)
    .fetch_optional(&mut **tx)
    .await?;
    let (quota, seq) =
        wave_row.ok_or_else(|| AppError::bad_request("Pendaftaran sedang tidak dibuka"))?;

    let counts = count_filled_by_wave(&mut **tx, &[input.wave_id]).await?;
    let filled_count = counts.get(&input.wave_id).copied().unwrap_or(0);
    if is_wave_full(&WaveCapacity {
        quota,
        filled_count,
    }) {
        return Err(AppError::conflict("WAVE_FULL", "Gelombang penuh"));
    }

    let registration_number = format!("{}-{seq:04}", input.wave_code);
    let app_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO admission_applications \
            (id, user_id, wave_id, registration_number, status, full_name, email, phone, \
             admission_type, target_grade_id, target_grade_level) \
         VALUES ($1, $2, $3, $4, 'DRAFT', $5, $6, $7, $8, $9, $10)",
    )
    .bind(app_id)
    .bind(input.user_id)
    .bind(input.wave_id)
    .bind(&registration_number)
    .bind(&input.full_name)
    .bind(&input.identifier)
    .bind(input.phone.as_deref())
    .bind(input.admission_type.map(AdmissionType::as_str))
    .bind(input.target_grade_id)
    .bind(input.target_grade_level)
    .execute(&mut **tx)
    .await?;

    insert_payment_and_welcome_tx(tx, app_id, input.registration_fee, &registration_number).await?;
    Ok(CreatedApplication {
        id: app_id,
        registration_number,
    })
}

pub async fn create_draft_application(
    pool: &PgPool,
    input: &CreateDraftInput,
) -> Result<CreatedApplication, AppError> {
    let mut tx = pool.begin().await?;
    let created = insert_draft_in_tx(&mut tx, input).await?;
    tx.commit().await?;
    Ok(created)
}

pub async fn ensure_draft_application(
    pool: &PgPool,
    user_id: Uuid,
    wave_id: Uuid,
    wave_code: &str,
    registration_fee: i64,
) -> Result<(bool, Uuid), AppError> {
    let mut tx = pool.begin().await?;
    if let Some(existing) = sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM admission_applications WHERE user_id = $1 AND deleted_at IS NULL",
    )
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await?
    {
        return Ok((false, existing));
    }

    let draft_input = CreateDraftInput {
        wave_id,
        wave_code: wave_code.to_owned(),
        registration_fee,
        user_id,
        full_name: String::new(),
        identifier: String::new(),
        phone: None,
        admission_type: None,
        target_grade_id: None,
        target_grade_level: None,
    };
    match insert_draft_in_tx(&mut tx, &draft_input).await {
        Ok(created) => {
            tx.commit().await?;
            Ok((true, created.id))
        }
        Err(AppError::Conflict { ref code, .. }) if code.as_deref() == Some("DUPLICATE_RECORD") => {
            let _ = tx.rollback().await;
            let existing = sqlx::query_scalar::<_, Uuid>(
                "SELECT id FROM admission_applications WHERE user_id = $1 AND deleted_at IS NULL",
            )
            .bind(user_id)
            .fetch_one(pool)
            .await?;
            Ok((false, existing))
        }
        Err(err) => Err(err),
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use chrono::NaiveDate;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn seed_wave(pool: &PgPool, code: &str, quota: i32) -> Result<Uuid, sqlx::Error> {
        let wave_id = Uuid::new_v4();
        let start = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap_or(NaiveDate::MIN);
        let end = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap_or(NaiveDate::MAX);
        sqlx::query(
            "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, 150000)",
        )
        .bind(wave_id)
        .bind(format!("Wave {code}"))
        .bind(code)
        .bind(Uuid::new_v4())
        .bind(start)
        .bind(end)
        .bind(quota)
        .execute(pool)
        .await?;
        Ok(wave_id)
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn create_draft_application_handles_concurrent_quota_race(pool: PgPool) -> TestResult {
        let wave_id = seed_wave(&pool, "RACE", 1).await?;
        let mut lock_tx = pool.begin().await?;
        sqlx::query("SELECT id FROM admission_waves WHERE id = $1 FOR UPDATE")
            .bind(wave_id)
            .fetch_one(&mut *lock_tx)
            .await?;

        let pool_clone = pool.clone();
        let racer_input = CreateDraftInput {
            wave_id,
            wave_code: "RACE".to_owned(),
            registration_fee: 150_000,
            user_id: Uuid::new_v4(),
            full_name: "Overflow".to_owned(),
            identifier: "overflow@test.id".to_owned(),
            phone: None,
            admission_type: None,
            target_grade_id: None,
            target_grade_level: None,
        };
        let racer =
            tokio::spawn(async move { create_draft_application(&pool_clone, &racer_input).await });
        tokio::time::sleep(Duration::from_millis(40)).await;

        let first_app = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO admission_applications (id, user_id, wave_id, registration_number, full_name, status) \
             VALUES ($1, $2, $3, 'RACE-0001', 'Seed', 'SUBMITTED')",
        )
        .bind(first_app)
        .bind(Uuid::new_v4())
        .bind(wave_id)
        .execute(&mut *lock_tx)
        .await?;
        sqlx::query(
            "INSERT INTO admission_payments (application_id, amount, status) VALUES ($1, 150000, 'VERIFIED')",
        )
        .bind(first_app)
        .execute(&mut *lock_tx)
        .await?;
        lock_tx.commit().await?;

        let full_err = racer.await?.err().ok_or("expected 409 wave full")?;
        assert_eq!(full_err.status_code(), axum::http::StatusCode::CONFLICT);
        assert_eq!(full_err.to_string(), "Gelombang penuh");

        let open_wave = seed_wave(&pool, "OPEN", 2).await?;
        let mk_input = |email: &str| CreateDraftInput {
            wave_id: open_wave,
            wave_code: "OPEN".to_owned(),
            registration_fee: 150_000,
            user_id: Uuid::new_v4(),
            full_name: "Santri".to_owned(),
            identifier: email.to_owned(),
            phone: None,
            admission_type: None,
            target_grade_id: None,
            target_grade_level: None,
        };
        let in1 = mk_input("a@test.id");
        let in2 = mk_input("b@test.id");
        let (r1, r2) = tokio::join!(
            create_draft_application(&pool, &in1),
            create_draft_application(&pool, &in2)
        );
        let (c1, c2) = (r1?, r2?);
        assert_ne!(c1.registration_number, c2.registration_number);
        let mut regs = [c1.registration_number, c2.registration_number];
        regs.sort();
        assert_eq!(regs, ["OPEN-0001", "OPEN-0002"]);
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn ensure_draft_application_is_idempotent_with_empty_full_name(
        pool: PgPool,
    ) -> TestResult {
        let wave_id = seed_wave(&pool, "ENS", 5).await?;
        let user_id = Uuid::new_v4();

        let (created1, id1) =
            ensure_draft_application(&pool, user_id, wave_id, "ENS", 150_000).await?;
        assert!(created1);
        let full_name: String =
            sqlx::query_scalar("SELECT full_name FROM admission_applications WHERE id = $1")
                .bind(id1)
                .fetch_one(&pool)
                .await?;
        assert_eq!(full_name, "");

        let (created2, id2) =
            ensure_draft_application(&pool, user_id, wave_id, "ENS", 150_000).await?;
        assert!(!created2);
        assert_eq!(id1, id2);
        Ok(())
    }
}
