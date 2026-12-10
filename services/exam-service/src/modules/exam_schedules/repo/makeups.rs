use chrono::{DateTime, Utc};
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_schedules::domain::{ExamSchedule, NewParticipant};
use crate::shared::policy::ExamType;

use super::read::find_by_id;
use super::write::lock_package_in_tx;

pub(crate) struct NewMakeupSchedule<'a> {
    pub(crate) package_id: Uuid,
    pub(crate) classroom_id: Uuid,
    pub(crate) semester_id: Uuid,
    pub(crate) event_id: Option<Uuid>,
    pub(crate) starts_at: DateTime<Utc>,
    pub(crate) ends_at: DateTime<Utc>,
    pub(crate) duration_minutes: i32,
    pub(crate) exam_type: ExamType,
    pub(crate) created_by_id: Uuid,
    pub(crate) makeup_of_id: Uuid,
    pub(crate) participants: &'a [NewParticipant],
}

fn is_unique_violation(err: &sqlx::Error) -> bool {
    matches!(
        err,
        sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("23505")
    )
}

async fn assert_not_on_live_makeup(
    tx: &mut Transaction<'_, Postgres>,
    original_id: Uuid,
    student_ids: &[Uuid],
) -> Result<(), ExamError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(original_id.to_string())
        .execute(&mut **tx)
        .await?;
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

async fn insert_participants(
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
    if !lock_package_in_tx(&mut tx, input.package_id).await? {
        tx.rollback().await?;
        return Ok(None);
    }
    let student_ids: Vec<Uuid> = input.participants.iter().map(|p| p.student_id).collect();
    assert_not_on_live_makeup(&mut tx, input.makeup_of_id, &student_ids).await?;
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
    .bind(input.starts_at)
    .bind(input.ends_at)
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

pub(crate) async fn add_participants(
    pool: &PgPool,
    schedule_id: Uuid,
    rows: &[NewParticipant],
    added_by_id: Uuid,
) -> Result<(), ExamError> {
    let mut tx = pool.begin().await?;
    let makeup_of_id: Option<Uuid> =
        sqlx::query_scalar("SELECT makeup_of_id FROM exam_schedules WHERE id = $1")
            .bind(schedule_id)
            .fetch_optional(&mut *tx)
            .await?
            .flatten();
    if let Some(original_id) = makeup_of_id {
        let student_ids: Vec<Uuid> = rows.iter().map(|r| r.student_id).collect();
        assert_not_on_live_makeup(&mut tx, original_id, &student_ids).await?;
    }
    insert_participants(&mut tx, schedule_id, rows, added_by_id).await?;
    tx.commit().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use chrono::Duration;

    use crate::modules::exam_schedules::domain::MakeupReason;
    use crate::modules::exam_schedules::repo::write::{NewExamSchedule, create_and_lock_package};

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
        let now = Utc::now();
        let orig = create_and_lock_package(
            pool,
            &NewExamSchedule {
                package_id: pkg_id,
                classroom_id: Uuid::new_v4(),
                semester_id: Uuid::new_v4(),
                event_id: None,
                starts_at: now + Duration::hours(1),
                ends_at: now + Duration::hours(3),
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

    #[sqlx::test(migrations = "./migrations")]
    async fn advisory_xact_lock_serializes_concurrent_makeup_and_participant_writes(
        pool: PgPool,
    ) -> TestResult {
        let (orig, pkg_id, user_id) = seed_original(&pool).await?;
        let s1 = Uuid::new_v4();
        let s2 = Uuid::new_v4();
        let s3 = Uuid::new_v4();
        let m_start = Utc::now() + Duration::hours(5);
        let m_end = m_start + Duration::hours(3);

        let p1 = [NewParticipant {
            student_id: s1,
            reason: MakeupReason::Sick,
            note: None,
        }];
        let input = NewMakeupSchedule {
            package_id: pkg_id,
            classroom_id: orig.classroom_id,
            semester_id: orig.semester_id,
            event_id: None,
            starts_at: m_start,
            ends_at: m_end,
            duration_minutes: 90,
            exam_type: orig.exam_type,
            created_by_id: user_id,
            makeup_of_id: orig.id,
            participants: &p1,
        };

        let (r1, r2) = tokio::join!(create_makeup(&pool, &input), create_makeup(&pool, &input));
        let ok_one = match (r1, r2) {
            (Ok(Some(m)), Err(err)) | (Err(err), Ok(Some(m))) => {
                assert_eq!(err.status_code(), StatusCode::CONFLICT);
                assert_eq!(err.to_string(), "Siswa sudah terdaftar di susulan lain");
                m
            }
            other => return Err(format!("expected 1 ok and 1 conflict, got {other:?}").into()),
        };

        let p2 = [NewParticipant {
            student_id: s2,
            reason: MakeupReason::Absent,
            note: None,
        }];
        let second = create_makeup(
            &pool,
            &NewMakeupSchedule {
                participants: &p2,
                ..input
            },
        )
        .await?
        .ok_or("missing second makeup")?;

        let p3 = [NewParticipant {
            student_id: s3,
            reason: MakeupReason::Other,
            note: None,
        }];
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
}
