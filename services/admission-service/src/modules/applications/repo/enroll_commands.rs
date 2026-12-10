use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::shared::enums::{APPLICATION_CHANGED_MESSAGE, AdmissionStatus};

const MAX_YEAR_RETRY: usize = 5;

enum EnrollAttempt {
    Done(String),
    RetryYear(Uuid),
}

fn app_changed_err() -> AppError {
    AppError::conflict("APPLICATION_CHANGED", APPLICATION_CHANGED_MESSAGE)
}

async fn fetch_app_academic_year(
    pool: &PgPool,
    application_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    sqlx::query_scalar(
        "SELECT w.academic_year_id \
         FROM admission_applications a \
         JOIN admission_waves w ON w.id = a.wave_id \
         WHERE a.id = $1 AND a.deleted_at IS NULL",
    )
    .bind(application_id)
    .fetch_optional(pool)
    .await
    .map_err(Into::into)
}

async fn acquire_nis_xact_lock(
    tx: &mut Transaction<'_, Postgres>,
    academic_year_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('admission_nis:' || $1::text))")
        .bind(academic_year_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

fn trim_non_empty(raw: Option<&str>) -> Option<&str> {
    raw.map(str::trim).filter(|s| !s.is_empty())
}

async fn transition_accepted_to_enrolling(
    tx: &mut Transaction<'_, Postgres>,
    application_id: Uuid,
    nis: &str,
) -> Result<(), AppError> {
    let res = sqlx::query(
        "UPDATE admission_applications \
         SET status = 'ENROLLING', nis = $2, updated_at = NOW() \
         WHERE id = $1 AND status = 'ACCEPTED' AND deleted_at IS NULL",
    )
    .bind(application_id)
    .bind(nis)
    .execute(&mut **tx)
    .await;

    match res {
        Ok(done) if done.rows_affected() == 1 => Ok(()),
        Ok(_) => Err(app_changed_err()),
        Err(sqlx::Error::Database(ref db_err)) if db_err.code().as_deref() == Some("23505") => Err(
            AppError::conflict("NIS_CONFLICT", "NIS sudah digunakan pendaftar lain"),
        ),
        Err(err) => Err(AppError::from(err)),
    }
}

fn resolve_enrolling_retry_nis(
    locked_nis: Option<&str>,
    req_nis: Option<&str>,
) -> Result<String, AppError> {
    if let Some(provided) = req_nis
        && locked_nis != Some(provided)
    {
        return Err(AppError::conflict(
            "NIS_CONFLICT",
            "NIS tidak dapat diubah setelah proses daftar ulang dimulai",
        ));
    }
    locked_nis
        .ok_or_else(|| AppError::bad_request("NIS belum disusun"))
        .map(str::to_owned)
}

async fn apply_enroll_status_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    application_id: Uuid,
    status: AdmissionStatus,
    locked_nis: Option<&str>,
    req_nis: Option<&str>,
) -> Result<String, AppError> {
    match status {
        AdmissionStatus::Accepted => {
            let target = req_nis
                .or(locked_nis)
                .ok_or_else(|| AppError::bad_request("NIS belum disusun"))?;
            transition_accepted_to_enrolling(tx, application_id, target).await?;
            Ok(target.to_owned())
        }
        AdmissionStatus::Enrolling => resolve_enrolling_retry_nis(locked_nis, req_nis),
        _ => Err(app_changed_err()),
    }
}

async fn try_begin_enroll_in_tx(
    pool: &PgPool,
    expected_ay_id: Uuid,
    application_id: Uuid,
    requested_nis: Option<&str>,
) -> Result<EnrollAttempt, AppError> {
    let mut tx = pool.begin().await?;
    acquire_nis_xact_lock(&mut tx, expected_ay_id).await?;
    let row: Option<(String, Option<String>, Uuid)> = sqlx::query_as(
        "SELECT a.status, a.nis, w.academic_year_id \
         FROM admission_applications a \
         JOIN admission_waves w ON w.id = a.wave_id \
         WHERE a.id = $1 AND a.deleted_at IS NULL \
         FOR UPDATE OF a",
    )
    .bind(application_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((status_raw, current_nis, actual_ay_id)) = row else {
        return Err(app_changed_err());
    };
    if actual_ay_id != expected_ay_id {
        tx.rollback().await?;
        return Ok(EnrollAttempt::RetryYear(actual_ay_id));
    }

    let status = status_raw
        .parse::<AdmissionStatus>()
        .map_err(|e| AppError::internal(e.to_string()))?;
    let locked_nis = trim_non_empty(current_nis.as_deref());
    let req_nis = trim_non_empty(requested_nis);
    let effective_nis =
        apply_enroll_status_in_tx(&mut tx, application_id, status, locked_nis, req_nis).await?;

    tx.commit().await?;
    Ok(EnrollAttempt::Done(effective_nis))
}

pub(in crate::modules::applications) async fn begin_enroll_tx(
    pool: &PgPool,
    application_id: Uuid,
    requested_nis: Option<&str>,
) -> Result<String, AppError> {
    let Some(mut ay_id) = fetch_app_academic_year(pool, application_id).await? else {
        return Err(AppError::not_found("Pendaftar tidak ditemukan"));
    };
    for _ in 0..MAX_YEAR_RETRY {
        match try_begin_enroll_in_tx(pool, ay_id, application_id, requested_nis).await? {
            EnrollAttempt::Done(nis) => return Ok(nis),
            EnrollAttempt::RetryYear(next_ay) => ay_id = next_ay,
        }
    }
    Err(app_changed_err())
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

    async fn seed_enroll_app(
        pool: &PgPool,
        status: &str,
        nis: Option<&str>,
    ) -> Result<Uuid, sqlx::Error> {
        let wave_id = Uuid::new_v4();
        let app_id = Uuid::new_v4();
        let start = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap_or(NaiveDate::MIN);
        let end = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap_or(NaiveDate::MIN);
        sqlx::query(
            "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee) \
             VALUES ($1, 'Gel', $2, $3, $4, $5, 10, 100000)",
        )
        .bind(wave_id)
        .bind(format!("E{}", &wave_id.to_string()[..8]))
        .bind(Uuid::new_v4())
        .bind(start)
        .bind(end)
        .execute(pool)
        .await?;
        sqlx::query(
            "INSERT INTO admission_applications (id, user_id, wave_id, registration_number, full_name, status, nis) \
             VALUES ($1, $2, $3, $4, 'Santri', $5, $6)",
        )
        .bind(app_id)
        .bind(Uuid::new_v4())
        .bind(wave_id)
        .bind(format!("EC-{}", &app_id.to_string()[..8]))
        .bind(status)
        .bind(nis)
        .execute(pool)
        .await?;
        Ok(app_id)
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn begin_enroll_tx_guards_enrolling_nis_and_verified_status_and_mark_enrolled(
        pool: PgPool,
    ) -> TestResult {
        let verified_id = seed_enroll_app(&pool, "VERIFIED", None).await?;
        assert!(matches!(
            begin_enroll_tx(&pool, verified_id, Some("262707999")).await,
            Err(AppError::Conflict { .. })
        ));
        let verified_nis: Option<String> =
            sqlx::query_scalar("SELECT nis FROM admission_applications WHERE id = $1")
                .bind(verified_id)
                .fetch_one(&pool)
                .await?;
        assert_eq!(verified_nis, None);

        let app_id = seed_enroll_app(&pool, "ACCEPTED", Some("262707001")).await?;
        let taken = begin_enroll_tx(&pool, app_id, None).await?;
        assert_eq!(taken, "262707001");

        let mismatch = begin_enroll_tx(&pool, app_id, Some("262707888")).await;
        assert!(matches!(mismatch, Err(AppError::Conflict { .. })));
        let stored_after_mismatch: Option<String> =
            sqlx::query_scalar("SELECT nis FROM admission_applications WHERE id = $1")
                .bind(app_id)
                .fetch_one(&pool)
                .await?;
        assert_eq!(stored_after_mismatch.as_deref(), Some("262707001"));

        assert_eq!(
            begin_enroll_tx(&pool, app_id, Some("262707001")).await?,
            "262707001"
        );
        assert_eq!(begin_enroll_tx(&pool, app_id, None).await?, "262707001");

        let other_id = seed_enroll_app(&pool, "ACCEPTED", None).await?;
        let dup = begin_enroll_tx(&pool, other_id, Some("262707001")).await;
        assert!(matches!(
            dup,
            Err(AppError::Conflict { code: Some(ref c), .. }) if c == "NIS_CONFLICT"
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
