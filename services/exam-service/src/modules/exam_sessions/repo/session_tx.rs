use jiff::Timestamp;
use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::exam_sessions::domain::absence_gap::ABSENCE_LOCK_MS;
use crate::modules::exam_sessions::domain::{ExamClient, ExamSession, ExamSessionStatus};

use super::session_patch::{
    PatchNullable, SessionPatch, lock_session_tx, update_session_with_patch,
};

fn token_given_patch(cur: &ExamSession, client: ExamClient, now: Timestamp) -> SessionPatch {
    SessionPatch {
        client: Some(client),
        requires_token_reentry: cur.requires_token_reentry.then_some(false),
        absent_since: if cur.requires_token_reentry {
            PatchNullable::Clear
        } else {
            PatchNullable::Keep
        },
        last_seen_at: if cur.requires_token_reentry {
            PatchNullable::Set(now)
        } else {
            PatchNullable::Keep
        },
        ..SessionPatch::default()
    }
}

pub(crate) async fn resume_or_bind_device_tx(
    pool: &PgPool,
    session_id: Uuid,
    client: ExamClient,
    device_id: &str,
    now: Timestamp,
) -> Result<ExamSession, AppError> {
    let mut tx = pool.begin().await?;
    let cur = lock_session_tx(&mut tx, session_id)
        .await?
        .ok_or_else(|| AppError::conflict("EXAM_ALREADY_SUBMITTED"))?;
    if cur.status != ExamSessionStatus::InProgress {
        return Err(AppError::conflict("EXAM_ALREADY_SUBMITTED"));
    }
    if cur.device_id.as_deref() == Some(device_id) {
        if !cur.requires_token_reentry && cur.client == client {
            tx.commit().await?;
            return Ok(cur);
        }
        let patch = token_given_patch(&cur, client, now);
        let updated = update_session_with_patch(&mut tx, &cur, &patch).await?;
        tx.commit().await?;
        return Ok(updated);
    }
    if cur.device_id.is_some() {
        return Err(AppError::conflict("SESSION_ON_OTHER_DEVICE"));
    }
    let patch = SessionPatch {
        device_id: PatchNullable::Set(device_id.to_owned()),
        ..token_given_patch(&cur, client, now)
    };
    let bound = update_session_with_patch(&mut tx, &cur, &patch).await?;
    tx.commit().await?;
    Ok(bound)
}

fn assert_resumable_unlocked(
    cur: &ExamSession,
    device_id: &str,
    code_ok: bool,
) -> Result<(), AppError> {
    if cur.device_id.as_deref().is_some_and(|b| b != device_id) {
        return Err(AppError::conflict("SESSION_ON_OTHER_DEVICE"));
    }
    if !code_ok {
        return Err(AppError::forbidden("WRONG_EXAM_TOKEN"));
    }
    Ok(())
}

pub(crate) async fn resume_session_tx(
    pool: &PgPool,
    session_id: Uuid,
    device_id: &str,
    client: ExamClient,
    code_ok: bool,
    now: Timestamp,
) -> Result<ExamSession, AppError> {
    let mut tx = pool.begin().await?;
    let cur = lock_session_tx(&mut tx, session_id)
        .await?
        .ok_or_else(|| AppError::not_found("SESSION_LOST").with("sessionLoss", "NOT_FOUND"))?;
    if cur.status != ExamSessionStatus::InProgress {
        return Err(AppError::conflict("EXAM_ALREADY_SUBMITTED"));
    }
    if cur.locked_by_violation {
        return Err(AppError::forbidden("SESSION_LOCKED_BY_VIOLATION"));
    }
    if let Some(absent_since) = cur.absent_since
        && now.duration_since(absent_since).as_millis() >= i128::from(ABSENCE_LOCK_MS)
    {
        let lock_patch = SessionPatch {
            locked_by_violation: Some(true),
            ..SessionPatch::default()
        };
        let _ = update_session_with_patch(&mut tx, &cur, &lock_patch).await?;
        tx.commit().await?;
        return Err(AppError::forbidden("SESSION_LOCKED_BY_ABSENCE"));
    }
    assert_resumable_unlocked(&cur, device_id, code_ok)?;
    let patch = SessionPatch {
        requires_token_reentry: Some(false),
        absent_since: PatchNullable::Clear,
        last_seen_at: PatchNullable::Set(now),
        client: Some(client),
        ..SessionPatch::default()
    };
    let resumed = update_session_with_patch(&mut tx, &cur, &patch).await?;
    tx.commit().await?;
    Ok(resumed)
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use jiff::SignedDuration;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn seed_session(
        pool: &PgPool,
        now: Timestamp,
        status: &str,
        device_id: Option<&str>,
    ) -> Result<Uuid, sqlx::Error> {
        let minutes_from_now =
            |minutes| jiff_sqlx::Timestamp::from(now + SignedDuration::from_mins(minutes));
        let (pkg_id, sched_id, sid) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        sqlx::query(
            "INSERT INTO exam_packages (id, title, subject_id, grade_id, status, created_by_id)
             VALUES ($1, 'Tx Pkg', $2, $3, 'LOCKED', $4)",
        )
        .bind(pkg_id)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .execute(pool)
        .await?;
        sqlx::query(
            "INSERT INTO exam_schedules
             (id, package_id, classroom_id, semester_id, starts_at, ends_at, duration_minutes, created_by_id)
             VALUES ($1, $2, $3, $4, $5, $6, 60, $7)",
        )
        .bind(sched_id)
        .bind(pkg_id)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(minutes_from_now(-30))
        .bind(minutes_from_now(60))
        .bind(Uuid::new_v4())
        .execute(pool)
        .await?;
        sqlx::query(
            "INSERT INTO exam_sessions
             (id, schedule_id, student_id, user_id, device_id, shuffle_seed, started_at, deadline,
              finalize_at, status, absent_since, requires_token_reentry)
             VALUES ($1, $2, $3, $4, $5, 'seed', $6, $7, $7, $8, $9, TRUE)",
        )
        .bind(sid)
        .bind(sched_id)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(device_id)
        .bind(minutes_from_now(-30))
        .bind(minutes_from_now(-1))
        .bind(status)
        .bind(minutes_from_now(-10))
        .execute(pool)
        .await?;
        Ok(sid)
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn a_released_session_opens_on_a_new_device_without_a_second_token(
        pool: PgPool,
    ) -> TestResult {
        let now = Timestamp::now();
        let sid = seed_session(&pool, now, "IN_PROGRESS", None).await?;

        let bound = resume_or_bind_device_tx(&pool, sid, ExamClient::Istiqra, "dev-2", now).await?;
        assert_eq!(bound.device_id.as_deref(), Some("dev-2"));
        assert!(!bound.requires_token_reentry);
        assert_eq!(bound.absent_since, None);
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn resume_session_tx_rejects_closed_session_before_absence_lock(
        pool: PgPool,
    ) -> TestResult {
        let now = Timestamp::now();
        let sid = seed_session(&pool, now, "EXPIRED", Some("dev-tx")).await?;

        let err = resume_session_tx(&pool, sid, "dev-tx", ExamClient::Istiqra, true, now)
            .await
            .err()
            .ok_or("expected conflict")?;
        assert_eq!(err.status_code(), StatusCode::CONFLICT);
        let locked: bool =
            sqlx::query_scalar("SELECT locked_by_violation FROM exam_sessions WHERE id = $1")
                .bind(sid)
                .fetch_one(&pool)
                .await?;
        assert!(!locked);
        Ok(())
    }
}
