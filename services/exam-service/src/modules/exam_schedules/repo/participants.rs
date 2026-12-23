use platform_core::error::AppError;
use platform_core::ids::dedup_uuids;
use std::collections::HashSet;

use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::exam_schedules::domain::ScheduleParticipant;

use super::{ParticipantRowDb, lock_schedule_family};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RemoveParticipantOutcome {
    Removed,
    NotMakeup,
    NotParticipant,
    HasSession,
    LastParticipant,
}

pub(crate) async fn list_participants(
    pool: &PgPool,
    schedule_id: Uuid,
) -> Result<Vec<ScheduleParticipant>, AppError> {
    let rows: Vec<ParticipantRowDb> = sqlx::query_as(
        "SELECT schedule_id, student_id, reason, note, added_by_id, created_at
         FROM exam_schedule_participants
         WHERE schedule_id = $1
         ORDER BY created_at ASC, id ASC",
    )
    .bind(schedule_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(ParticipantRowDb::into_entity)
        .collect()
}

pub(crate) async fn find_participation(
    pool: &PgPool,
    schedule_id: Uuid,
    student_id: Uuid,
) -> Result<Option<ScheduleParticipant>, AppError> {
    let row: Option<ParticipantRowDb> = sqlx::query_as(
        "SELECT schedule_id, student_id, reason, note, added_by_id, created_at
         FROM exam_schedule_participants
         WHERE schedule_id = $1 AND student_id = $2",
    )
    .bind(schedule_id)
    .bind(student_id)
    .fetch_optional(pool)
    .await?;
    row.map(ParticipantRowDb::into_entity).transpose()
}

async fn check_remove_preconditions(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    schedule_id: Uuid,
    student_id: Uuid,
) -> Result<Option<RemoveParticipantOutcome>, AppError> {
    let is_member: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM exam_schedule_participants
             WHERE schedule_id = $1 AND student_id = $2
         )",
    )
    .bind(schedule_id)
    .bind(student_id)
    .fetch_one(&mut **tx)
    .await?;
    if !is_member {
        return Ok(Some(RemoveParticipantOutcome::NotParticipant));
    }
    let has_session: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM exam_sessions
             WHERE schedule_id = $1 AND student_id = $2
         )",
    )
    .bind(schedule_id)
    .bind(student_id)
    .fetch_one(&mut **tx)
    .await?;
    if has_session {
        return Ok(Some(RemoveParticipantOutcome::HasSession));
    }
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM exam_schedule_participants WHERE schedule_id = $1",
    )
    .bind(schedule_id)
    .fetch_one(&mut **tx)
    .await?;
    if count <= 1 {
        return Ok(Some(RemoveParticipantOutcome::LastParticipant));
    }
    Ok(None)
}

pub(crate) async fn remove_participant(
    pool: &PgPool,
    schedule_id: Uuid,
    student_id: Uuid,
) -> Result<RemoveParticipantOutcome, AppError> {
    let mut tx = pool.begin().await?;
    let makeup_of_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT makeup_of_id FROM exam_schedules WHERE id = $1 AND kind = 'MAKEUP'",
    )
    .bind(schedule_id)
    .fetch_optional(&mut *tx)
    .await?
    .flatten();
    let Some(original_id) = makeup_of_id else {
        tx.rollback().await?;
        return Ok(RemoveParticipantOutcome::NotMakeup);
    };
    lock_schedule_family(&mut tx, original_id).await?;
    if let Some(outcome) = check_remove_preconditions(&mut tx, schedule_id, student_id).await? {
        tx.rollback().await?;
        return Ok(outcome);
    }
    let res = sqlx::query(
        "DELETE FROM exam_schedule_participants p
         WHERE p.schedule_id = $1
           AND p.student_id = $2
           AND NOT EXISTS (
               SELECT 1 FROM exam_sessions s
               WHERE s.schedule_id = p.schedule_id AND s.student_id = p.student_id
           )",
    )
    .bind(schedule_id)
    .bind(student_id)
    .execute(&mut *tx)
    .await?;
    if res.rows_affected() == 0 {
        tx.rollback().await?;
        return Ok(RemoveParticipantOutcome::HasSession);
    }
    tx.commit().await?;
    Ok(RemoveParticipantOutcome::Removed)
}

pub(crate) async fn list_participant_student_ids_for_schedules(
    pool: &PgPool,
    schedule_ids: &[Uuid],
) -> Result<HashSet<Uuid>, AppError> {
    let unique = dedup_uuids(schedule_ids.iter().copied());
    if unique.is_empty() {
        return Ok(HashSet::new());
    }
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT student_id FROM exam_schedule_participants WHERE schedule_id = ANY($1)",
    )
    .bind(&unique)
    .fetch_all(pool)
    .await?;
    Ok(ids.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use jiff::{SignedDuration, Timestamp};

    use crate::modules::exam_schedules::domain::{MakeupReason, NewParticipant};
    use crate::modules::exam_schedules::repo::makeups::{NewMakeupSchedule, create_makeup};
    use crate::modules::exam_schedules::repo::write::{NewExamSchedule, create_and_lock_package};
    use crate::shared::policy::ExamType;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn seed_original(
        pool: &PgPool,
    ) -> Result<
        (
            crate::modules::exam_schedules::domain::ExamSchedule,
            Uuid,
            Uuid,
        ),
        Box<dyn std::error::Error>,
    > {
        let user_id = Uuid::new_v4();
        let pkg_id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO exam_packages (id, title, subject_id, grade_id, status, created_by_id)
             VALUES ($1, 'PH', $2, $3, 'APPROVED', $4)",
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
        .ok_or("seed orig failed")?;
        Ok((orig, pkg_id, user_id))
    }

    async fn seed_makeup_with_students(
        pool: &PgPool,
        students: &[Uuid],
    ) -> Result<Uuid, Box<dyn std::error::Error>> {
        let (orig, pkg_id, user_id) = seed_original(pool).await?;
        let rows: Vec<NewParticipant> = students
            .iter()
            .map(|&student_id| NewParticipant {
                student_id,
                reason: MakeupReason::Sick,
                note: None,
            })
            .collect();
        let makeup = create_makeup(
            pool,
            &NewMakeupSchedule {
                package_id: pkg_id,
                classroom_id: orig.classroom_id,
                semester_id: orig.semester_id,
                event_id: None,
                starts_at: orig.ends_at + SignedDuration::from_hours(2),
                ends_at: orig.ends_at + SignedDuration::from_hours(5),
                duration_minutes: 90,
                exam_type: orig.exam_type,
                created_by_id: user_id,
                makeup_of_id: orig.id,
                participants: &rows,
            },
        )
        .await?
        .ok_or("seed makeup failed")?;
        Ok(makeup.id)
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn concurrent_repo_remove_never_empties_makeup(pool: PgPool) -> TestResult {
        let s1 = Uuid::new_v4();
        let s2 = Uuid::new_v4();
        let makeup_id = seed_makeup_with_students(&pool, &[s1, s2]).await?;

        let (r1, r2) = tokio::join!(
            remove_participant(&pool, makeup_id, s1),
            remove_participant(&pool, makeup_id, s2)
        );
        let outcomes = (r1?, r2?);
        assert!(
            matches!(
                outcomes,
                (
                    RemoveParticipantOutcome::Removed,
                    RemoveParticipantOutcome::LastParticipant
                ) | (
                    RemoveParticipantOutcome::LastParticipant,
                    RemoveParticipantOutcome::Removed
                )
            ),
            "expected Removed + LastParticipant, got {outcomes:?}"
        );
        let remaining: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM exam_schedule_participants WHERE schedule_id = $1",
        )
        .bind(makeup_id)
        .fetch_one(&pool)
        .await?;
        assert_eq!(remaining, 1);
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn concurrent_double_delete_returns_removed_and_not_participant(
        pool: PgPool,
    ) -> TestResult {
        let s1 = Uuid::new_v4();
        let s2 = Uuid::new_v4();
        let makeup_id = seed_makeup_with_students(&pool, &[s1, s2]).await?;

        let (r1, r2) = tokio::join!(
            remove_participant(&pool, makeup_id, s1),
            remove_participant(&pool, makeup_id, s1)
        );
        let outcomes = (r1?, r2?);
        assert!(
            matches!(
                outcomes,
                (
                    RemoveParticipantOutcome::Removed,
                    RemoveParticipantOutcome::NotParticipant
                ) | (
                    RemoveParticipantOutcome::NotParticipant,
                    RemoveParticipantOutcome::Removed
                )
            ),
            "expected Removed + NotParticipant, got {outcomes:?}"
        );
        Ok(())
    }
}
