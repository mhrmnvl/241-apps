use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::shared::enums::{APPLICATION_CHANGED_MESSAGE, AdmissionPaymentStatus, AdmissionStatus};

#[derive(Debug, FromRow)]
struct LockedDecisionRow {
    status: String,
    payment_status: Option<String>,
}

fn app_changed_err() -> AppError {
    AppError::conflict("APPLICATION_CHANGED", APPLICATION_CHANGED_MESSAGE)
}

async fn ensure_active_exists(pool: &PgPool, application_id: Uuid) -> Result<(), AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM admission_applications WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(application_id)
    .fetch_one(pool)
    .await?;
    if !exists {
        return Err(AppError::not_found("Pendaftar tidak ditemukan"));
    }
    Ok(())
}

async fn lock_for_decision(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    application_id: Uuid,
    allowed: &[AdmissionStatus],
    require_verified_payment: bool,
) -> Result<(), AppError> {
    let locked: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM admission_applications WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(application_id)
    .fetch_optional(&mut **tx)
    .await?;
    if locked.is_none() {
        return Err(app_changed_err());
    }
    let row: LockedDecisionRow = sqlx::query_as(
        "SELECT a.status, p.status AS payment_status \
         FROM admission_applications a \
         LEFT JOIN admission_payments p ON p.application_id = a.id \
         WHERE a.id = $1",
    )
    .bind(application_id)
    .fetch_one(&mut **tx)
    .await?;
    let status = row
        .status
        .parse::<AdmissionStatus>()
        .map_err(|e| AppError::internal(e.to_string()))?;
    let payment_status = row
        .payment_status
        .map(|s| {
            s.parse::<AdmissionPaymentStatus>()
                .map_err(|e| AppError::internal(e.to_string()))
        })
        .transpose()?;
    if !allowed.contains(&status)
        || (require_verified_payment && payment_status != Some(AdmissionPaymentStatus::Verified))
    {
        return Err(app_changed_err());
    }
    Ok(())
}

pub(in crate::modules::applications) async fn set_accepted_tx(
    pool: &PgPool,
    application_id: Uuid,
    admin_id: Uuid,
    note: Option<&str>,
) -> Result<(), AppError> {
    ensure_active_exists(pool, application_id).await?;
    let mut tx = pool.begin().await?;
    lock_for_decision(&mut tx, application_id, &[AdmissionStatus::Verified], true).await?;
    sqlx::query(
        "UPDATE admission_applications \
         SET status = 'ACCEPTED', decided_by_id = $2, decided_at = NOW(), \
             decision_note = $3, updated_at = NOW() \
         WHERE id = $1",
    )
    .bind(application_id)
    .bind(admin_id)
    .bind(note)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

pub(in crate::modules::applications) async fn set_rejected_tx(
    pool: &PgPool,
    application_id: Uuid,
    admin_id: Uuid,
    reason: &str,
    only_verified: bool,
) -> Result<(), AppError> {
    ensure_active_exists(pool, application_id).await?;
    let mut tx = pool.begin().await?;
    let allowed: &[AdmissionStatus] = if only_verified {
        &[AdmissionStatus::Verified]
    } else {
        &[AdmissionStatus::Submitted, AdmissionStatus::Verified]
    };
    lock_for_decision(&mut tx, application_id, allowed, false).await?;
    sqlx::query(
        "UPDATE admission_applications \
         SET status = 'REJECTED', decided_by_id = $2, decided_at = NOW(), \
             decision_note = $3, updated_at = NOW() \
         WHERE id = $1",
    )
    .bind(application_id)
    .bind(admin_id)
    .bind(reason)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

pub(in crate::modules::applications) async fn set_nis(
    pool: &PgPool,
    application_id: Uuid,
    nis: &str,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE admission_applications SET nis = $2, updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(application_id)
    .bind(nis)
    .execute(pool)
    .await?;
    Ok(())
}

pub(in crate::modules::applications) async fn set_enrolling(
    pool: &PgPool,
    application_id: Uuid,
) -> Result<(), AppError> {
    let res = sqlx::query(
        "UPDATE admission_applications SET status = 'ENROLLING', updated_at = NOW() \
         WHERE id = $1 AND status = 'ACCEPTED' AND deleted_at IS NULL",
    )
    .bind(application_id)
    .execute(pool)
    .await?;
    if res.rows_affected() != 1 {
        return Err(app_changed_err());
    }
    Ok(())
}

pub(in crate::modules::applications) async fn mark_enrolled(
    pool: &PgPool,
    application_id: Uuid,
    enrolled_student_id: Uuid,
) -> Result<(), AppError> {
    let res = sqlx::query(
        "UPDATE admission_applications \
         SET status = 'ENROLLED', enrolled_student_id = $2, enrolled_at = NOW(), updated_at = NOW() \
         WHERE id = $1 AND status = 'ENROLLING' AND deleted_at IS NULL",
    )
    .bind(application_id)
    .bind(enrolled_student_id)
    .execute(pool)
    .await?;
    if res.rows_affected() != 1 {
        return Err(app_changed_err());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn seed_app(pool: &PgPool, status: &str, pay_status: &str) -> Result<Uuid, sqlx::Error> {
        let wave_id = Uuid::new_v4();
        let app_id = Uuid::new_v4();
        let start = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap_or(NaiveDate::MIN);
        let end = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap_or(NaiveDate::MIN);
        sqlx::query(
            "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee) \
             VALUES ($1, 'Gel', $2, $3, $4, $5, 10, 100000)",
        )
        .bind(wave_id)
        .bind(format!("D{}", &wave_id.to_string()[..8]))
        .bind(Uuid::new_v4())
        .bind(start)
        .bind(end)
        .execute(pool)
        .await?;
        sqlx::query(
            "INSERT INTO admission_applications (id, user_id, wave_id, registration_number, full_name, status) \
             VALUES ($1, $2, $3, $4, 'Santri', $5)",
        )
        .bind(app_id)
        .bind(Uuid::new_v4())
        .bind(wave_id)
        .bind(format!("DEC-{}", &app_id.to_string()[..8]))
        .bind(status)
        .execute(pool)
        .await?;
        sqlx::query(
            "INSERT INTO admission_payments (application_id, amount, status) VALUES ($1, 100000, $2)",
        )
        .bind(app_id)
        .bind(pay_status)
        .execute(pool)
        .await?;
        Ok(app_id)
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn accept_and_reject_for_update_race_allows_single_winner(pool: PgPool) -> TestResult {
        let app_id = seed_app(&pool, "VERIFIED", "VERIFIED").await?;
        let admin = Uuid::new_v4();
        let (r_acc, r_rej) = tokio::join!(
            set_accepted_tx(&pool, app_id, admin, Some("Lulus")),
            set_rejected_tx(&pool, app_id, admin, "Batal", false)
        );
        let ok_count = [&r_acc, &r_rej].into_iter().filter(|r| r.is_ok()).count();
        let conflict_count = [&r_acc, &r_rej]
            .into_iter()
            .filter(|r| matches!(r, Err(AppError::Conflict { .. })))
            .count();
        assert_eq!(ok_count, 1);
        assert_eq!(conflict_count, 1);

        let sub_id = seed_app(&pool, "SUBMITTED", "PENDING").await?;
        assert!(matches!(
            set_rejected_tx(&pool, sub_id, admin, "Alasan", true).await,
            Err(AppError::Conflict { .. })
        ));
        set_rejected_tx(&pool, sub_id, admin, "Alasan", false).await?;
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn enrolling_and_mark_enrolled_set_student_id_and_enrolled_at_atomically(
        pool: PgPool,
    ) -> TestResult {
        let app_id = seed_app(&pool, "ACCEPTED", "VERIFIED").await?;
        set_enrolling(&pool, app_id).await?;
        assert!(matches!(
            set_enrolling(&pool, app_id).await,
            Err(AppError::Conflict { .. })
        ));

        let s1 = Uuid::new_v4();
        let s2 = Uuid::new_v4();
        let (m1, m2) = tokio::join!(
            mark_enrolled(&pool, app_id, s1),
            mark_enrolled(&pool, app_id, s2)
        );
        let wins = [&m1, &m2].into_iter().filter(|r| r.is_ok()).count();
        assert_eq!(wins, 1);

        let (st, sid, enrolled_at): (String, Option<Uuid>, Option<chrono::DateTime<chrono::Utc>>) =
            sqlx::query_as(
                "SELECT status, enrolled_student_id, enrolled_at FROM admission_applications WHERE id = $1",
            )
            .bind(app_id)
            .fetch_one(&pool)
            .await?;
        assert_eq!(st, "ENROLLED");
        assert!(sid == Some(s1) || sid == Some(s2));
        assert!(enrolled_at.is_some());
        Ok(())
    }
}
