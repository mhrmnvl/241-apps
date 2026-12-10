mod commands;
mod queries;
mod queue;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::shared::enums::AdmissionStatus;

pub(in crate::modules::enrollments) use commands::{lock_nis, set_nisn, set_placement, write_nis};
pub(in crate::modules::enrollments) use queries::{
    find_nis_candidates, find_placement_status, find_process_state, is_nis_locked,
};
pub(in crate::modules::enrollments) use queue::find_queue;

#[derive(Debug, Clone)]
pub(in crate::modules::enrollments) struct EnrollmentYearLock {
    pub academic_year_id: Uuid,
    pub locked_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone)]
pub(in crate::modules::enrollments) struct NisCandidateRow {
    pub application_id: Uuid,
    pub full_name: String,
    pub registration_number: String,
    pub status: AdmissionStatus,
    pub grade_level: Option<i32>,
    pub current_nis: Option<String>,
    pub student_id: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub(in crate::modules::enrollments) struct ProcessState {
    pub status: AdmissionStatus,
    pub nis: Option<String>,
    pub nisn: Option<String>,
    pub target_grade_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::modules::enrollments) enum SetPlacementOutcome {
    Updated { nis_cleared: bool },
    NotFound,
    AlreadyEnrollingOrEnrolled,
    NisLocked,
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;
    use crate::shared::enums::AdmissionType;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn seed_wave(pool: &PgPool, ay_id: Uuid) -> Result<Uuid, sqlx::Error> {
        let wave_id = Uuid::new_v4();
        let start = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap_or(NaiveDate::MIN);
        let end = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap_or(NaiveDate::MIN);
        sqlx::query(
            "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee) \
             VALUES ($1, 'Gel 1', $2, $3, $4, $5, 10, 100000)",
        )
        .bind(wave_id)
        .bind(format!("EN{}", &wave_id.to_string()[..6]))
        .bind(ay_id)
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
        name: &str,
        status: &str,
        nis: Option<&str>,
        level: Option<i32>,
    ) -> Result<Uuid, sqlx::Error> {
        let app_id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO admission_applications \
                (id, user_id, wave_id, registration_number, full_name, status, nis, target_grade_level) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(app_id)
        .bind(Uuid::new_v4())
        .bind(wave_id)
        .bind(reg)
        .bind(name)
        .bind(status)
        .bind(nis)
        .bind(level)
        .execute(pool)
        .await?;
        Ok(app_id)
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn write_nis_swaps_colliding_values_under_xact_lock_and_lock_nis_conflicts_once(
        pool: PgPool,
    ) -> TestResult {
        let ay_id = Uuid::new_v4();
        let wave_id = seed_wave(&pool, ay_id).await?;
        let app_a = seed_app(
            &pool,
            wave_id,
            "EN-1",
            "Ahmad",
            "ACCEPTED",
            Some("262707002"),
            Some(7),
        )
        .await?;
        let app_b = seed_app(
            &pool,
            wave_id,
            "EN-2",
            "Budi",
            "ACCEPTED",
            Some("262707001"),
            Some(7),
        )
        .await?;

        write_nis(
            &pool,
            ay_id,
            &[
                (app_a, "262707001".to_owned()),
                (app_b, "262707002".to_owned()),
            ],
        )
        .await?;

        let nis_a: Option<String> =
            sqlx::query_scalar("SELECT nis FROM admission_applications WHERE id = $1")
                .bind(app_a)
                .fetch_one(&pool)
                .await?;
        let nis_b: Option<String> =
            sqlx::query_scalar("SELECT nis FROM admission_applications WHERE id = $1")
                .bind(app_b)
                .fetch_one(&pool)
                .await?;
        assert_eq!(nis_a.as_deref(), Some("262707001"));
        assert_eq!(nis_b.as_deref(), Some("262707002"));

        let admin = Uuid::new_v4();
        let (l1, l2) = tokio::join!(lock_nis(&pool, ay_id, admin), lock_nis(&pool, ay_id, admin));
        let ok_count = [&l1, &l2]
            .into_iter()
            .filter(|r| matches!(r, Ok(Some(_))))
            .count();
        let conflict_count = [&l1, &l2]
            .into_iter()
            .filter(|r| matches!(r, Ok(None)))
            .count();
        assert_eq!(ok_count, 1);
        assert_eq!(conflict_count, 1);
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn set_placement_clears_nis_on_level_change_and_blocks_when_locked(
        pool: PgPool,
    ) -> TestResult {
        let ay_id = Uuid::new_v4();
        let wave_id = seed_wave(&pool, ay_id).await?;
        let app_unlocked = seed_app(
            &pool,
            wave_id,
            "EN-10",
            "Citra",
            "ACCEPTED",
            Some("262707001"),
            Some(7),
        )
        .await?;
        let grade8 = Uuid::new_v4();

        let res = set_placement(&pool, app_unlocked, AdmissionType::Transfer, grade8, 8).await?;
        assert_eq!(res, SetPlacementOutcome::Updated { nis_cleared: true });
        let nis_after: Option<String> =
            sqlx::query_scalar("SELECT nis FROM admission_applications WHERE id = $1")
                .bind(app_unlocked)
                .fetch_one(&pool)
                .await?;
        assert_eq!(nis_after, None);

        let app_locked = seed_app(
            &pool,
            wave_id,
            "EN-11",
            "Dewi",
            "ACCEPTED",
            Some("262707002"),
            Some(7),
        )
        .await?;
        lock_nis(&pool, ay_id, Uuid::new_v4()).await?;
        let blocked = set_placement(&pool, app_locked, AdmissionType::Transfer, grade8, 8).await?;
        assert_eq!(blocked, SetPlacementOutcome::NisLocked);
        Ok(())
    }
}
