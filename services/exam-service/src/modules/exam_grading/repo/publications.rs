use jiff::Timestamp;
use service_kit::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::exam_grading::domain::MAX_PERMANENT_FAILURES;

const ERROR_MAX: usize = 300;

#[derive(Debug, Clone, FromRow)]
pub(crate) struct PublicationCandidate {
    pub(crate) session_id: Uuid,
}

fn truncate_error(reason: &str) -> String {
    reason.chars().take(ERROR_MAX).collect()
}

pub(crate) async fn find_candidates(
    pool: &PgPool,
    now: Timestamp,
    limit: i64,
    exclude_session_ids: &[Uuid],
) -> Result<Vec<PublicationCandidate>, AppError> {
    let rows: Vec<PublicationCandidate> = sqlx::query_as(
        "SELECT session_id
         FROM score_publications
         WHERE status = 'PENDING'
           AND permanent_failures < $1
           AND NOT (session_id = ANY($2))
           AND (
               last_attempt_at IS NULL
               OR last_attempt_at <= $3::timestamptz
                 - LEAST(POWER(2, LEAST(attempts, 10)), 60) * INTERVAL '1 minute'
           )
         ORDER BY last_attempt_at ASC NULLS FIRST, id ASC
         LIMIT $4",
    )
    .bind(MAX_PERMANENT_FAILURES)
    .bind(exclude_session_ids)
    .bind(jiff_sqlx::Timestamp::from(now))
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub(crate) async fn mark_sent(
    pool: &PgPool,
    session_id: Uuid,
    at: Timestamp,
    expected_graded_at: Option<Timestamp>,
) -> Result<bool, AppError> {
    let mut tx = pool.begin().await?;
    let current: Option<Option<jiff_sqlx::Timestamp>> =
        sqlx::query_scalar("SELECT graded_at FROM exam_sessions WHERE id = $1 FOR SHARE")
            .bind(session_id)
            .fetch_optional(&mut *tx)
            .await?;
    if current.map(|opt| opt.map(jiff_sqlx::Timestamp::to_jiff)) != Some(expected_graded_at) {
        return Ok(false);
    }
    let res = sqlx::query(
        "UPDATE score_publications
         SET status = 'SENT', sent_at = $2, last_attempt_at = $2, last_error = NULL, updated_at = now()
         WHERE session_id = $1 AND status = 'PENDING'",
    )
    .bind(session_id)
    .bind(jiff_sqlx::Timestamp::from(at))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(res.rows_affected() > 0)
}

pub(crate) async fn mark_failed(
    pool: &PgPool,
    session_id: Uuid,
    at: Timestamp,
    reason: &str,
    permanent: bool,
    expected_graded_at: Option<Timestamp>,
) -> Result<bool, AppError> {
    let mut tx = pool.begin().await?;
    let current: Option<Option<jiff_sqlx::Timestamp>> =
        sqlx::query_scalar("SELECT graded_at FROM exam_sessions WHERE id = $1 FOR SHARE")
            .bind(session_id)
            .fetch_optional(&mut *tx)
            .await?;
    if current.map(|opt| opt.map(jiff_sqlx::Timestamp::to_jiff)) != Some(expected_graded_at) {
        return Ok(false);
    }
    let perm_inc: i32 = i32::from(permanent);
    let res = sqlx::query(
        "UPDATE score_publications
         SET attempts = attempts + 1,
             permanent_failures = permanent_failures + $3,
             last_attempt_at = $2,
             last_error = $4,
             updated_at = now()
         WHERE session_id = $1 AND status = 'PENDING'",
    )
    .bind(session_id)
    .bind(jiff_sqlx::Timestamp::from(at))
    .bind(perm_inc)
    .bind(truncate_error(reason))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(res.rows_affected() > 0)
}
