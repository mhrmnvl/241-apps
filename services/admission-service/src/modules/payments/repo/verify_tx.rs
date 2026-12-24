use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::rollover::{TargetWaveSummary, rollover_unverified};
use crate::modules::applicant::{AdmissionPaymentDto, load_payment_by_id};
use crate::modules::waves::{WaveCapacity, count_filled_by_wave, is_wave_full};
use crate::shared::enums::AdmissionPaymentStatus;

#[derive(Debug)]
pub(in crate::modules::payments) enum VerifyQuotaOutcome {
    NotFound,
    NoProof,
    WaveChanged,
    AlreadyVerified,
    InvalidStatus,
    Full,
    Verified {
        payment: Box<AdmissionPaymentDto>,
        moved_application_ids: Vec<Uuid>,
        target_wave: Option<TargetWaveSummary>,
    },
}

#[derive(Debug, FromRow)]
struct LockedWaveRow {
    id: Uuid,
    academic_year_id: Uuid,
    start_date: jiff_sqlx::Date,
    quota: i32,
}

#[derive(Debug, FromRow)]
struct PaymentLockCheckRow {
    status: String,
    proof_file_id: Option<Uuid>,
}

async fn lock_wave(
    tx: &mut Transaction<'_, Postgres>,
    wave_id: Uuid,
) -> Result<Option<LockedWaveRow>, AppError> {
    let row: Option<LockedWaveRow> = sqlx::query_as(
        "SELECT id, academic_year_id, start_date, quota \
         FROM admission_waves WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(wave_id)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(row)
}

async fn lock_app_and_payment(
    tx: &mut Transaction<'_, Postgres>,
    application_id: Uuid,
    payment_id: Uuid,
) -> Result<Option<(Uuid, AdmissionPaymentStatus, Option<Uuid>)>, AppError> {
    let app_wave_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT wave_id FROM admission_applications WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(application_id)
    .fetch_optional(&mut **tx)
    .await?;
    let Some(app_wave_id) = app_wave_id else {
        return Ok(None);
    };
    let row: Option<PaymentLockCheckRow> = sqlx::query_as(
        "SELECT status, proof_file_id FROM admission_payments \
         WHERE id = $1 AND application_id = $2 FOR UPDATE",
    )
    .bind(payment_id)
    .bind(application_id)
    .fetch_optional(&mut **tx)
    .await?;
    let Some(curr) = row else {
        return Ok(None);
    };
    let status = curr
        .status
        .parse::<AdmissionPaymentStatus>()
        .map_err(|e| AppError::internal(e.to_string()))?;
    Ok(Some((app_wave_id, status, curr.proof_file_id)))
}

async fn check_locked_payment(
    tx: &mut Transaction<'_, Postgres>,
    application_id: Uuid,
    payment_id: Uuid,
    wave: &LockedWaveRow,
) -> Result<Option<VerifyQuotaOutcome>, AppError> {
    let Some((app_wave_id, status, proof_file_id)) =
        lock_app_and_payment(tx, application_id, payment_id).await?
    else {
        return Ok(Some(VerifyQuotaOutcome::NoProof));
    };
    if status == AdmissionPaymentStatus::Unpaid || proof_file_id.is_none() {
        return Ok(Some(VerifyQuotaOutcome::NoProof));
    }
    if app_wave_id != wave.id {
        return Ok(Some(VerifyQuotaOutcome::WaveChanged));
    }
    if status == AdmissionPaymentStatus::Verified {
        return Ok(Some(VerifyQuotaOutcome::AlreadyVerified));
    }
    if status != AdmissionPaymentStatus::Pending {
        return Ok(Some(VerifyQuotaOutcome::InvalidStatus));
    }
    let filled_before = count_filled_by_wave(&mut **tx, &[wave.id])
        .await?
        .get(&wave.id)
        .copied()
        .unwrap_or(0);
    if is_wave_full(&WaveCapacity {
        quota: wave.quota,
        filled_count: filled_before,
    }) {
        return Ok(Some(VerifyQuotaOutcome::Full));
    }
    Ok(None)
}

async fn apply_verify_and_rollover(
    tx: &mut Transaction<'_, Postgres>,
    wave: &LockedWaveRow,
    payment_id: Uuid,
    note: Option<&str>,
    admin_id: Uuid,
    today: Date,
) -> Result<(AdmissionPaymentDto, Vec<Uuid>, Option<TargetWaveSummary>), AppError> {
    sqlx::query(
        "UPDATE admission_payments \
         SET status = 'VERIFIED', note = $2, verified_by_id = $3, verified_at = now(), updated_at = now() \
         WHERE id = $1",
    )
    .bind(payment_id)
    .bind(note)
    .bind(admin_id)
    .execute(&mut **tx)
    .await?;
    let payment = load_payment_by_id(&mut **tx, payment_id).await?;

    let filled_after = count_filled_by_wave(&mut **tx, &[wave.id])
        .await?
        .get(&wave.id)
        .copied()
        .unwrap_or(0);
    let (moved_application_ids, target_wave) = if is_wave_full(&WaveCapacity {
        quota: wave.quota,
        filled_count: filled_after,
    }) {
        rollover_unverified(
            tx,
            wave.id,
            wave.academic_year_id,
            wave.start_date.to_jiff(),
            today,
        )
        .await?
    } else {
        (Vec::new(), None)
    };
    Ok((payment, moved_application_ids, target_wave))
}

pub(in crate::modules::payments) async fn verify_within_quota(
    pool: &PgPool,
    today: Date,
    application_id: Uuid,
    payment_id: Uuid,
    note: Option<&str>,
    admin_id: Uuid,
) -> Result<VerifyQuotaOutcome, AppError> {
    let mut tx = pool.begin().await?;
    let wave_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT wave_id FROM admission_applications WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(application_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(wave_id) = wave_id else {
        return Ok(VerifyQuotaOutcome::NotFound);
    };
    let Some(wave) = lock_wave(&mut tx, wave_id).await? else {
        return Ok(VerifyQuotaOutcome::NotFound);
    };
    if let Some(early) = check_locked_payment(&mut tx, application_id, payment_id, &wave).await? {
        return Ok(early);
    }

    let (payment, moved_application_ids, target_wave) =
        apply_verify_and_rollover(&mut tx, &wave, payment_id, note, admin_id, today).await?;
    tx.commit().await?;
    Ok(VerifyQuotaOutcome::Verified {
        payment: Box::new(payment),
        moved_application_ids,
        target_wave,
    })
}

#[cfg(test)]
mod tests {
    use jiff::SignedDuration;
    use platform_core::time::jakarta_tz;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::super::commands::{RejectOutcome, reject_payment};
    use super::*;
    use crate::shared::time::admission_today;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn seed_w(
        pool: &PgPool,
        ay: Uuid,
        code: &str,
        start_offset: i64,
        quota: i32,
        fee: i64,
    ) -> Result<Uuid, sqlx::Error> {
        let id = Uuid::new_v4();
        let today = admission_today(&jakarta_tz());
        let start = today + SignedDuration::from_hours(24 * (start_offset));
        let end = start + SignedDuration::from_hours(24 * (30));
        sqlx::query(
            "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee, is_active) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, true)",
        )
        .bind(id)
        .bind(format!("Gelombang {code}"))
        .bind(code)
        .bind(ay)
        .bind(jiff_sqlx::Date::from(start))
        .bind(jiff_sqlx::Date::from(end))
        .bind(quota)
        .bind(fee)
        .execute(pool)
        .await?;
        Ok(id)
    }

    async fn seed_ap(
        pool: &PgPool,
        wave: Uuid,
        reg: &str,
        app_st: &str,
        pay_st: &str,
    ) -> Result<(Uuid, Uuid), sqlx::Error> {
        let aid = Uuid::new_v4();
        let uid = Uuid::new_v4();
        let pid = Uuid::new_v4();
        let fid = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO admission_applications (id, user_id, wave_id, registration_number, full_name, status) \
             VALUES ($1, $2, $3, $4, 'S', $5)",
        )
        .bind(aid)
        .bind(uid)
        .bind(wave)
        .bind(reg)
        .bind(app_st)
        .execute(pool)
        .await?;
        sqlx::query(
            "INSERT INTO files (id, application_id, filename, original_name, mime_type, size_bytes, storage_key) \
             VALUES ($1, $2, 'p.pdf', 'p.pdf', 'application/pdf', 10, 'admission/payments/p.pdf')",
        )
        .bind(fid)
        .bind(aid)
        .execute(pool)
        .await?;
        sqlx::query(
            "INSERT INTO admission_payments (id, application_id, amount, status, proof_file_id) \
             VALUES ($1, $2, 100000, $3, $4)",
        )
        .bind(pid)
        .bind(aid)
        .bind(pay_st)
        .bind(fid)
        .execute(pool)
        .await?;
        Ok((aid, pid))
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn concurrent_verify_allows_only_one_and_rolls_over_all_movable_statuses(
        pool: PgPool,
    ) -> TestResult {
        let ay = Uuid::new_v4();
        let today = admission_today(&jakarta_tz());
        let w1 = seed_w(&pool, ay, "R1", -5, 1, 100_000).await?;
        let (a1, p1) = seed_ap(&pool, w1, "R1-0001", "SUBMITTED", "PENDING").await?;
        let (a2, p2) = seed_ap(&pool, w1, "R1-0002", "DRAFT", "PENDING").await?;

        let admin = Uuid::new_v4();
        let (o1, o2) = tokio::join!(
            verify_within_quota(&pool, today, a1, p1, None, admin),
            verify_within_quota(&pool, today, a2, p2, None, admin)
        );
        let (r1, r2) = (o1?, o2?);
        let v_count = [&r1, &r2]
            .into_iter()
            .filter(|o| matches!(o, VerifyQuotaOutcome::Verified { .. }))
            .count();
        let f_count = [&r1, &r2]
            .into_iter()
            .filter(|o| matches!(o, VerifyQuotaOutcome::Full))
            .count();
        assert_eq!(v_count, 1);
        assert_eq!(f_count, 1);

        let w2 = seed_w(&pool, ay, "R2", 5, 5, 220_000).await?;
        let _ = seed_ap(&pool, w2, "R2-0001", "SUBMITTED", "VERIFIED").await?;
        let _w3 = seed_w(&pool, ay, "R3", 10, 5, 300_000).await?;
        let w_src = seed_w(&pool, ay, "R0", -10, 1, 100_000).await?;
        let (seat, seat_p) = seed_ap(&pool, w_src, "R0-0001", "SUBMITTED", "PENDING").await?;
        let (m_draft, _) = seed_ap(&pool, w_src, "R0-0002", "DRAFT", "PENDING").await?;
        let (m_sub, _) = seed_ap(&pool, w_src, "R0-0003", "SUBMITTED", "REJECTED").await?;
        let (m_rev, _) = seed_ap(&pool, w_src, "R0-0004", "REVISION_NEEDED", "PENDING").await?;
        let (m_ver, _) = seed_ap(&pool, w_src, "R0-0005", "VERIFIED", "REJECTED").await?;

        let res = verify_within_quota(&pool, today, seat, seat_p, None, admin).await?;
        match res {
            VerifyQuotaOutcome::Verified {
                moved_application_ids,
                target_wave,
                ..
            } => {
                let target = target_wave.ok_or("missing target")?;
                assert_eq!(target.name, "Gelombang R2");
                assert_eq!(target.registration_fee, 220_000);
                assert_eq!(moved_application_ids.len(), 4);
                for id in [m_draft, m_sub, m_rev, m_ver] {
                    assert!(moved_application_ids.contains(&id));
                }
            }
            other => return Err(format!("unexpected: {other:?}").into()),
        }
        let (wid, amt): (Uuid, i64) = sqlx::query_as(
            "SELECT a.wave_id, p.amount FROM admission_applications a JOIN admission_payments p ON p.application_id = a.id WHERE a.id = $1",
        )
        .bind(m_ver)
        .fetch_one(&pool)
        .await?;
        assert_eq!(wid, w2);
        assert_eq!(amt, 220_000);
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn concurrent_verify_and_reject_produces_single_winner(pool: PgPool) -> TestResult {
        let ay = Uuid::new_v4();
        let today = admission_today(&jakarta_tz());
        let w1 = seed_w(&pool, ay, "VR", -5, 10, 100_000).await?;
        let admin = Uuid::new_v4();

        for idx in 0..8 {
            let (aid, pid) =
                seed_ap(&pool, w1, &format!("VR-{idx:04}"), "SUBMITTED", "PENDING").await?;
            let (v_res, r_res) = tokio::join!(
                verify_within_quota(&pool, today, aid, pid, None, admin),
                reject_payment(&pool, aid, pid, "Bukti buram", admin)
            );
            match (v_res?, r_res?) {
                (VerifyQuotaOutcome::Verified { .. }, RejectOutcome::AlreadyVerified) => {
                    let st: String =
                        sqlx::query_scalar("SELECT status FROM admission_payments WHERE id = $1")
                            .bind(pid)
                            .fetch_one(&pool)
                            .await?;
                    assert_eq!(st, "VERIFIED");
                }
                (VerifyQuotaOutcome::InvalidStatus, RejectOutcome::Rejected(_)) => {
                    let st: String =
                        sqlx::query_scalar("SELECT status FROM admission_payments WHERE id = $1")
                            .bind(pid)
                            .fetch_one(&pool)
                            .await?;
                    assert_eq!(st, "REJECTED");
                }
                other => return Err(format!("unexpected concurrent outcome: {other:?}").into()),
            }
        }
        Ok(())
    }
}
