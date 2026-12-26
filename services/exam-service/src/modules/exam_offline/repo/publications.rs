use jiff::Timestamp;
use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::exam_offline::domain::OfflineResult;

use super::{OfflineResultRow, RESULT_COLS};

const ERROR_MAX: usize = 300;

fn truncate_error(reason: &str) -> String {
    reason.chars().take(ERROR_MAX).collect()
}

pub(crate) async fn queue_publication(
    pool: &PgPool,
    schedule_id: Uuid,
    student_ids: &[Uuid],
) -> Result<usize, AppError> {
    if student_ids.is_empty() {
        return Ok(0);
    }
    let res = sqlx::query(
        "UPDATE exam_offline_results
         SET publication_status = 'PENDING',
             publication_attempts = 0,
             publication_error = NULL,
             last_attempt_at = NULL,
             updated_at = now()
         WHERE schedule_id = $1
           AND student_id = ANY($2)
           AND raw_score IS NOT NULL
           AND (publication_status IS NULL OR publication_status IN ('PENDING', 'FAILED'))",
    )
    .bind(schedule_id)
    .bind(student_ids)
    .execute(pool)
    .await?;
    Ok(usize::try_from(res.rows_affected()).unwrap_or(0))
}

pub(crate) async fn find_candidates(
    pool: &PgPool,
    now: Timestamp,
    limit: i64,
    exclude_ids: &[Uuid],
) -> Result<Vec<OfflineResult>, AppError> {
    let sql = format!(
        "SELECT {RESULT_COLS}
         FROM exam_offline_results
         WHERE publication_status = 'PENDING'
           AND raw_score IS NOT NULL
           AND NOT (id = ANY($1))
           AND (
               last_attempt_at IS NULL
               OR last_attempt_at <= $2::timestamptz
                 - LEAST(POWER(2, LEAST(publication_attempts, 10)), 60) * INTERVAL '1 minute'
           )
         ORDER BY last_attempt_at ASC NULLS FIRST, id ASC
         LIMIT $3"
    );
    let rows: Vec<OfflineResultRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(exclude_ids)
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(limit)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(TryInto::try_into).collect()
}

pub(crate) async fn mark_sent(
    pool: &PgPool,
    id: Uuid,
    at: Timestamp,
    expected_entered_at: Timestamp,
) -> Result<bool, AppError> {
    let res = sqlx::query(
        "UPDATE exam_offline_results
         SET publication_status = 'SENT',
             sent_at = $3,
             last_attempt_at = $3,
             publication_error = NULL,
             updated_at = now()
         WHERE id = $1
           AND entered_at = $2
           AND publication_status = 'PENDING'",
    )
    .bind(id)
    .bind(jiff_sqlx::Timestamp::from(expected_entered_at))
    .bind(jiff_sqlx::Timestamp::from(at))
    .execute(pool)
    .await?;
    Ok(res.rows_affected() > 0)
}

pub(crate) async fn mark_failed(
    pool: &PgPool,
    id: Uuid,
    at: Timestamp,
    reason: &str,
    permanent: bool,
    expected_entered_at: Timestamp,
) -> Result<bool, AppError> {
    let next_status = if permanent { "FAILED" } else { "PENDING" };
    let res = sqlx::query(
        "UPDATE exam_offline_results
         SET publication_status = $3,
             publication_attempts = publication_attempts + 1,
             last_attempt_at = $4,
             publication_error = $5,
             updated_at = now()
         WHERE id = $1
           AND entered_at = $2
           AND publication_status = 'PENDING'",
    )
    .bind(id)
    .bind(jiff_sqlx::Timestamp::from(expected_entered_at))
    .bind(next_status)
    .bind(jiff_sqlx::Timestamp::from(at))
    .bind(truncate_error(reason))
    .execute(pool)
    .await?;
    Ok(res.rows_affected() > 0)
}
