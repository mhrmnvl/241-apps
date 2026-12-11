mod commands;
mod placement;
mod queries;
mod queue;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::modules::enrollments::domain::nis_policy::NisPlan;
use crate::shared::enums::AdmissionStatus;

pub(in crate::modules::enrollments) use commands::{execute_nis_compose_tx, lock_nis, set_nisn};
pub(in crate::modules::enrollments) use placement::set_placement;
pub(in crate::modules::enrollments) use queries::{
    find_nis_candidates, find_placement_status, find_process_state, is_nis_locked,
};
pub(in crate::modules::enrollments) use queue::find_queue;

#[derive(Debug, Clone)]
pub(in crate::modules::enrollments) struct ComposedNisTxResult {
    pub candidates: Vec<NisCandidateRow>,
    pub plan: NisPlan,
    pub changes: Vec<(Uuid, String)>,
}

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

    use platform_core::error::AppError;

    use super::*;
    use crate::modules::enrollments::domain::nis_policy::{NisCandidate, plan_nis};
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

        commands::write_nis(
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

    fn plan_test_changes(
        candidates: &[NisCandidateRow],
        year_code: &str,
        locked: bool,
        expected_changes: Option<i64>,
    ) -> Result<(NisPlan, Vec<(Uuid, String)>), AppError> {
        let policy_in: Vec<NisCandidate> = candidates
            .iter()
            .map(|c| NisCandidate {
                application_id: c.application_id,
                full_name: c.full_name.clone(),
                registration_number: c.registration_number.clone(),
                grade_level: c.grade_level,
                current_nis: c.current_nis.clone(),
            })
            .collect();
        let plan = plan_nis(&policy_in, year_code, locked)?;
        if let Some(exp) = expected_changes
            && plan.changes != exp
        {
            return Err(AppError::conflict("NIS_PLAN_CHANGED", "changed"));
        }
        let changes = plan
            .assignments
            .iter()
            .filter(|a| a.previous.as_deref() != Some(a.nis.as_str()))
            .map(|a| (a.application_id, a.nis.clone()))
            .collect();
        Ok((plan, changes))
    }

    async fn run_concurrent_compose(
        pool: &PgPool,
        ay_id: Uuid,
        year_code: &str,
        expected_changes: Option<i64>,
    ) -> Result<ComposedNisTxResult, AppError> {
        execute_nis_compose_tx(pool, ay_id, |c, locked| {
            plan_test_changes(c, year_code, locked, expected_changes)
        })
        .await
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn concurrent_compose_and_lock_serialize_without_deadlock_or_stale_overwrite(
        pool: PgPool,
    ) -> TestResult {
        let ay_id = Uuid::new_v4();
        let wave_id = seed_wave(&pool, ay_id).await?;
        let app_a = seed_app(
            &pool,
            wave_id,
            "CC-1",
            "Ahmad",
            "ACCEPTED",
            Some("262707002"),
            Some(7),
        )
        .await?;
        let app_b = seed_app(
            &pool,
            wave_id,
            "CC-2",
            "Budi",
            "ACCEPTED",
            Some("262707001"),
            Some(7),
        )
        .await?;

        let (r1, r2) = tokio::join!(
            run_concurrent_compose(&pool, ay_id, "2627", Some(2)),
            run_concurrent_compose(&pool, ay_id, "2627", Some(2)),
        );
        let ok_cnt = [&r1, &r2].into_iter().filter(|r| r.is_ok()).count();
        let conflict_cnt = [&r1, &r2]
            .into_iter()
            .filter(|r| matches!(r, Err(AppError::Conflict { .. })))
            .count();
        assert_eq!(ok_cnt, 1);
        assert_eq!(conflict_cnt, 1);

        let app_c = seed_app(
            &pool,
            wave_id,
            "CC-3",
            "Citra",
            "ACCEPTED",
            Some("262707009"),
            Some(7),
        )
        .await?;
        let (comp_res, lock_res) = tokio::join!(
            run_concurrent_compose(&pool, ay_id, "2627", Some(1)),
            lock_nis(&pool, ay_id, Uuid::new_v4()),
        );
        assert!(matches!(lock_res, Ok(Some(_))));
        let c_nis: Option<String> =
            sqlx::query_scalar("SELECT nis FROM admission_applications WHERE id = $1")
                .bind(app_c)
                .fetch_one(&pool)
                .await?;
        match comp_res {
            Ok(res) => {
                assert_eq!(res.changes.len(), 1);
                assert_eq!(c_nis.as_deref(), Some("262707003"));
            }
            Err(AppError::Conflict { .. }) => assert_eq!(c_nis.as_deref(), Some("262707009")),
            Err(other) => return Err(other.into()),
        }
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
        Ok(())
    }

    async fn assert_placement_round_state(
        pool: &PgPool,
        ay_id: Uuid,
        app_c: Uuid,
        prefix: &str,
        outcome: SetPlacementOutcome,
    ) -> TestResult {
        let (lvl, nis): (Option<i32>, Option<String>) = sqlx::query_as(
            "SELECT target_grade_level, nis FROM admission_applications WHERE id = $1",
        )
        .bind(app_c)
        .fetch_one(pool)
        .await?;
        let exp8 = format!("{prefix}08003");
        let exp7 = format!("{prefix}07003");
        match outcome {
            SetPlacementOutcome::Updated { nis_cleared: true } => {
                assert_eq!(lvl, Some(8));
                assert!(nis.is_none() || nis.as_deref() == Some(exp8.as_str()));
            }
            SetPlacementOutcome::NisLocked => {
                assert!(is_nis_locked(pool, ay_id).await?);
                assert_eq!(lvl, Some(7));
                assert_eq!(nis.as_deref(), Some(exp7.as_str()));
            }
            other => return Err(format!("unexpected placement outcome: {other:?}").into()),
        }
        Ok(())
    }

    async fn seed_round_apps(
        pool: &PgPool,
        wave_id: Uuid,
        round: usize,
        prefix: &str,
    ) -> Result<Uuid, sqlx::Error> {
        let nis_a = format!("{prefix}07002");
        let nis_b = format!("{prefix}07001");
        let nis_c = format!("{prefix}07003");
        for (idx, (name, nis)) in [("Ahmad", nis_a), ("Budi", nis_b)].into_iter().enumerate() {
            let reg = format!("LC-{round}-{idx}");
            seed_app(pool, wave_id, &reg, name, "ACCEPTED", Some(&nis), Some(7)).await?;
        }
        let reg_c = format!("LC-{round}-2");
        seed_app(
            pool,
            wave_id,
            &reg_c,
            "Citra",
            "ACCEPTED",
            Some(&nis_c),
            Some(7),
        )
        .await
    }

    async fn verify_placement_compose_round(pool: &PgPool, round: usize) -> TestResult {
        let ay_id = Uuid::new_v4();
        let wave_id = seed_wave(pool, ay_id).await?;
        let grade8 = Uuid::new_v4();
        let prefix = format!("{:02}{:02}", 26 + round, 27 + round);
        let app_c = seed_round_apps(pool, wave_id, round, &prefix).await?;

        let (p_res, c_res, l_res) = tokio::join!(
            set_placement(pool, app_c, AdmissionType::Transfer, grade8, 8),
            run_concurrent_compose(pool, ay_id, &prefix, None),
            async {
                if round.is_multiple_of(2) {
                    lock_nis(pool, ay_id, Uuid::new_v4()).await
                } else {
                    Ok(None)
                }
            }
        );
        assert!(c_res.is_ok(), "compose failed on round {round}: {c_res:?}");
        assert!(l_res.is_ok(), "lock failed on round {round}: {l_res:?}");
        assert_placement_round_state(pool, ay_id, app_c, &prefix, p_res?).await
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn concurrent_set_placement_and_compose_respect_lock_order_without_deadlock(
        pool: PgPool,
    ) -> TestResult {
        for round in 0..6 {
            verify_placement_compose_round(&pool, round).await?;
        }
        Ok(())
    }
}
