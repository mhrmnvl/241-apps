use jiff::Timestamp;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_schedules::domain::{ExamSchedule, NewParticipant};
use crate::shared::policy::ExamType;

use super::lock_schedule_family;
use super::read::find_by_id;
use super::write::lock_package_in_tx;

pub(crate) struct NewMakeupSchedule<'a> {
    pub(crate) package_id: Uuid,
    pub(crate) classroom_id: Uuid,
    pub(crate) semester_id: Uuid,
    pub(crate) event_id: Option<Uuid>,
    pub(crate) starts_at: Timestamp,
    pub(crate) ends_at: Timestamp,
    pub(crate) duration_minutes: i32,
    pub(crate) exam_type: ExamType,
    pub(crate) created_by_id: Uuid,
    pub(crate) makeup_of_id: Uuid,
    pub(crate) participants: &'a [NewParticipant],
}

#[derive(FromRow)]
struct OriginalLivenessRow {
    status: String,
    ends_at: jiff_sqlx::Timestamp,
}

fn is_unique_violation(err: &sqlx::Error) -> bool {
    matches!(
        err,
        sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("23505")
    )
}

pub(crate) async fn assert_no_live_makeup_clash(
    tx: &mut Transaction<'_, Postgres>,
    original_id: Uuid,
    student_ids: &[Uuid],
) -> Result<(), ExamError> {
    let clash: Option<Uuid> = sqlx::query_scalar(
        "SELECT p.id
         FROM exam_schedule_participants p
         JOIN exam_schedules s ON s.id = p.schedule_id
         WHERE p.student_id = ANY($1)
           AND s.makeup_of_id = $2
           AND s.status = 'SCHEDULED'
           AND s.ends_at > NOW()
         LIMIT 1",
    )
    .bind(student_ids)
    .bind(original_id)
    .fetch_optional(&mut **tx)
    .await?;
    if clash.is_some() {
        return Err(ExamError::conflict(
            "MAKEUP_CLASH",
            "Siswa sudah terdaftar di susulan lain",
        ));
    }
    Ok(())
}

async fn assert_original_live_for_makeup(
    tx: &mut Transaction<'_, Postgres>,
    original_id: Uuid,
    makeup_starts_at: Timestamp,
) -> Result<(), ExamError> {
    let row: Option<OriginalLivenessRow> = sqlx::query_as(
        "SELECT status, ends_at FROM exam_schedules WHERE id = $1 AND kind = 'REGULAR'",
    )
    .bind(original_id)
    .fetch_optional(&mut **tx)
    .await?;
    let Some(orig) = row else {
        return Err(ExamError::not_found("Jadwal tidak ditemukan"));
    };
    if orig.status != "SCHEDULED" {
        return Err(ExamError::conflict(
            "SCHEDULE_CANCELLED",
            "Jadwal ujian sudah dibatalkan",
        ));
    }
    if makeup_starts_at < orig.ends_at.to_jiff() {
        return Err(ExamError::bad_request(
            "Susulan harus dimulai setelah ujian utama berakhir",
        ));
    }
    Ok(())
}

pub(crate) async fn insert_participants(
    tx: &mut Transaction<'_, Postgres>,
    schedule_id: Uuid,
    rows: &[NewParticipant],
    added_by_id: Uuid,
) -> Result<(), ExamError> {
    for row in rows {
        let res = sqlx::query(
            "INSERT INTO exam_schedule_participants
             (schedule_id, student_id, reason, note, added_by_id)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(schedule_id)
        .bind(row.student_id)
        .bind(row.reason.as_str())
        .bind(row.note.as_deref())
        .bind(added_by_id)
        .execute(&mut **tx)
        .await;
        if let Err(err) = res {
            if is_unique_violation(&err) {
                return Err(ExamError::conflict(
                    "MAKEUP_CLASH",
                    "Siswa sudah terdaftar di susulan ini",
                ));
            }
            return Err(ExamError::from(err));
        }
    }
    Ok(())
}

pub(crate) async fn create_makeup(
    pool: &PgPool,
    input: &NewMakeupSchedule<'_>,
) -> Result<Option<ExamSchedule>, ExamError> {
    let mut tx = pool.begin().await?;
    lock_schedule_family(&mut tx, input.makeup_of_id).await?;
    assert_original_live_for_makeup(&mut tx, input.makeup_of_id, input.starts_at).await?;
    if !lock_package_in_tx(&mut tx, input.package_id).await? {
        tx.rollback().await?;
        return Ok(None);
    }
    let student_ids: Vec<Uuid> = input.participants.iter().map(|p| p.student_id).collect();
    assert_no_live_makeup_clash(&mut tx, input.makeup_of_id, &student_ids).await?;
    let makeup_id: Uuid = sqlx::query_scalar(
        "INSERT INTO exam_schedules
         (package_id, delivery_mode, classroom_id, semester_id, event_id,
          starts_at, ends_at, duration_minutes, min_submit_minutes,
          type, kind, makeup_of_id, created_by_id)
         VALUES ($1, 'ONLINE', $2, $3, $4, $5, $6, $7, 0, $8, 'MAKEUP', $9, $10)
         RETURNING id",
    )
    .bind(input.package_id)
    .bind(input.classroom_id)
    .bind(input.semester_id)
    .bind(input.event_id)
    .bind(jiff_sqlx::Timestamp::from(input.starts_at))
    .bind(jiff_sqlx::Timestamp::from(input.ends_at))
    .bind(input.duration_minutes)
    .bind(input.exam_type.as_str())
    .bind(input.makeup_of_id)
    .bind(input.created_by_id)
    .fetch_one(&mut *tx)
    .await?;
    insert_participants(&mut tx, makeup_id, input.participants, input.created_by_id).await?;
    tx.commit().await?;
    find_by_id(pool, makeup_id).await
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use jiff::SignedDuration;

    use crate::modules::exam_schedules::domain::MakeupReason;
    use crate::modules::exam_schedules::repo::makeup_participants::add_participants;
    use crate::modules::exam_schedules::repo::window::{
        ScheduleWindowFields, UpdateWindowOutcome, update_window,
    };
    use crate::modules::exam_schedules::repo::write::{
        CancelOutcome, NewExamSchedule, cancel, create_and_lock_package,
    };

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn seed_original(pool: &PgPool) -> Result<(ExamSchedule, Uuid, Uuid), ExamError> {
        let user_id = Uuid::new_v4();
        let pkg_id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO exam_packages (id, title, subject_id, grade_id, status, created_by_id)
             VALUES ($1, 'UTS', $2, $3, 'APPROVED', $4)",
        )
        .bind(pkg_id)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(user_id)
        .execute(pool)
        .await?;
        let now = Timestamp::now();
        let orig = create_and_lock_package(
            pool,
            &NewExamSchedule {
                package_id: pkg_id,
                classroom_id: Uuid::new_v4(),
                semester_id: Uuid::new_v4(),
                event_id: None,
                starts_at: now + SignedDuration::from_hours(1),
                ends_at: now + SignedDuration::from_hours(3),
                duration_minutes: 90,
                min_submit_minutes: 0,
                exam_type: ExamType::Daily,
                created_by_id: user_id,
            },
        )
        .await?
        .ok_or_else(|| ExamError::internal("seed failed"))?;
        Ok((orig, pkg_id, user_id))
    }

    fn makeup_input<'a>(
        orig: &ExamSchedule,
        pkg_id: Uuid,
        user_id: Uuid,
        starts_at: Timestamp,
        participants: &'a [NewParticipant],
    ) -> NewMakeupSchedule<'a> {
        NewMakeupSchedule {
            package_id: pkg_id,
            classroom_id: orig.classroom_id,
            semester_id: orig.semester_id,
            event_id: None,
            starts_at,
            ends_at: starts_at + SignedDuration::from_hours(3),
            duration_minutes: 90,
            exam_type: orig.exam_type,
            created_by_id: user_id,
            makeup_of_id: orig.id,
            participants,
        }
    }

    fn participant(student_id: Uuid) -> NewParticipant {
        NewParticipant {
            student_id,
            reason: MakeupReason::Sick,
            note: None,
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn advisory_xact_lock_serializes_concurrent_makeup_and_participant_writes(
        pool: PgPool,
    ) -> TestResult {
        let (orig, pkg_id, user_id) = seed_original(&pool).await?;
        let m_start = Timestamp::now() + SignedDuration::from_hours(5);
        let p1 = [participant(Uuid::new_v4())];
        let input = makeup_input(&orig, pkg_id, user_id, m_start, &p1);

        let (r1, r2) = tokio::join!(create_makeup(&pool, &input), create_makeup(&pool, &input));
        let ok_one = match (r1, r2) {
            (Ok(Some(m)), Err(err)) | (Err(err), Ok(Some(m))) => {
                assert_eq!(err.status_code(), StatusCode::CONFLICT);
                assert_eq!(err.to_string(), "Siswa sudah terdaftar di susulan lain");
                m
            }
            other => return Err(format!("expected 1 ok and 1 conflict, got {other:?}").into()),
        };

        let p2 = [participant(Uuid::new_v4())];
        let second = create_makeup(&pool, &makeup_input(&orig, pkg_id, user_id, m_start, &p2))
            .await?
            .ok_or("missing second makeup")?;
        let p3 = [participant(Uuid::new_v4())];
        let (a1, a2) = tokio::join!(
            add_participants(&pool, ok_one.id, &p3, user_id),
            add_participants(&pool, second.id, &p3, user_id)
        );
        match (a1, a2) {
            (Ok(()), Err(err)) | (Err(err), Ok(())) => {
                assert_eq!(err.status_code(), StatusCode::CONFLICT);
                assert_eq!(err.to_string(), "Siswa sudah terdaftar di susulan lain");
            }
            other => return Err(format!("expected 1 ok and 1 conflict, got {other:?}").into()),
        }
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn concurrent_create_makeup_and_cancel_original_keeps_invariant(
        pool: PgPool,
    ) -> TestResult {
        for _ in 0..4 {
            let (orig, pkg_id, user_id) = seed_original(&pool).await?;
            let p = [participant(Uuid::new_v4())];
            let input = makeup_input(
                &orig,
                pkg_id,
                user_id,
                orig.ends_at + SignedDuration::from_hours(2),
                &p,
            );

            let (mk_res, cancel_res) =
                tokio::join!(create_makeup(&pool, &input), cancel(&pool, orig.id));
            match (mk_res, cancel_res?) {
                (Ok(Some(_)), CancelOutcome::HasLiveMakeups)
                | (Err(_), CancelOutcome::CancelledOk) => {}
                other => return Err(format!("unexpected race outcome: {other:?}").into()),
            }

            let orig_status: String =
                sqlx::query_scalar("SELECT status FROM exam_schedules WHERE id = $1")
                    .bind(orig.id)
                    .fetch_one(&pool)
                    .await?;
            let live_makeups: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM exam_schedules
                 WHERE makeup_of_id = $1 AND status = 'SCHEDULED'",
            )
            .bind(orig.id)
            .fetch_one(&pool)
            .await?;
            assert!(!(orig_status == "CANCELLED" && live_makeups > 0));
        }
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn concurrent_create_makeup_and_extend_original_never_overlaps(
        pool: PgPool,
    ) -> TestResult {
        for _ in 0..4 {
            let (orig, pkg_id, user_id) = seed_original(&pool).await?;
            let m_start = orig.ends_at + SignedDuration::from_hours(2);
            let p = [participant(Uuid::new_v4())];
            let input = makeup_input(&orig, pkg_id, user_id, m_start, &p);
            let extend = ScheduleWindowFields {
                starts_at: orig.starts_at,
                ends_at: m_start + SignedDuration::from_hours(1),
                duration_minutes: orig.duration_minutes,
                min_submit_minutes: 0,
                exam_type: orig.exam_type,
                event_id: None,
            };

            let (mk_res, ext_res) = tokio::join!(
                create_makeup(&pool, &input),
                update_window(&pool, orig.id, &extend)
            );
            match (mk_res, ext_res?) {
                (Ok(Some(_)), UpdateWindowOutcome::OriginalOverlapsMakeup)
                | (Err(_), UpdateWindowOutcome::Updated(_)) => {}
                other => return Err(format!("unexpected overlap outcome: {other:?}").into()),
            }

            let orig_ends: jiff_sqlx::Timestamp =
                sqlx::query_scalar("SELECT ends_at FROM exam_schedules WHERE id = $1")
                    .bind(orig.id)
                    .fetch_one(&pool)
                    .await?;
            let min_start: Option<jiff_sqlx::Timestamp> = sqlx::query_scalar(
                "SELECT MIN(starts_at) FROM exam_schedules
                 WHERE makeup_of_id = $1 AND status = 'SCHEDULED'",
            )
            .bind(orig.id)
            .fetch_one(&pool)
            .await?;
            if let Some(mk_start) = min_start {
                assert!(orig_ends.to_jiff() <= mk_start.to_jiff());
            }
        }
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn concurrent_add_participants_and_cancel_makeup_never_inserts_into_cancelled(
        pool: PgPool,
    ) -> TestResult {
        let (orig, pkg_id, user_id) = seed_original(&pool).await?;
        let p0 = [participant(Uuid::new_v4())];
        let makeup = create_makeup(
            &pool,
            &makeup_input(
                &orig,
                pkg_id,
                user_id,
                orig.ends_at + SignedDuration::from_hours(2),
                &p0,
            ),
        )
        .await?
        .ok_or("missing makeup")?;

        let s_race = Uuid::new_v4();
        let row_race = [participant(s_race)];
        let (add_res, cancel_res) = tokio::join!(
            add_participants(&pool, makeup.id, &row_race, user_id),
            cancel(&pool, makeup.id)
        );
        assert_eq!(cancel_res?, CancelOutcome::CancelledOk);
        if let Err(err) = add_res {
            assert_eq!(err.status_code(), StatusCode::CONFLICT);
            let count: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM exam_schedule_participants
                 WHERE schedule_id = $1 AND student_id = $2",
            )
            .bind(makeup.id)
            .bind(s_race)
            .fetch_one(&pool)
            .await?;
            assert_eq!(count, 0);
        }

        let s_after = Uuid::new_v4();
        let after = add_participants(&pool, makeup.id, &[participant(s_after)], user_id).await;
        assert_eq!(
            after.err().map(|e| e.status_code()),
            Some(StatusCode::CONFLICT)
        );
        let after_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM exam_schedule_participants
             WHERE schedule_id = $1 AND student_id = $2",
        )
        .bind(makeup.id)
        .bind(s_after)
        .fetch_one(&pool)
        .await?;
        assert_eq!(after_count, 0);
        Ok(())
    }
}
