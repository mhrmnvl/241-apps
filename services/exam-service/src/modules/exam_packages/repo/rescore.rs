use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_packages::repo::read::load_paper_sources;
use crate::modules::questions::{
    AnswerPayload, ExamAnswerForScoring, ItemResolution, PaperSource, compute_session_result,
};

pub(crate) struct ItemKeyAdjustment {
    pub(crate) package_id: Uuid,
    pub(crate) question_id: Uuid,
    pub(crate) resolution: ItemResolution,
    pub(crate) override_content: Option<Value>,
    pub(crate) adjusted_by_id: Uuid,
    pub(crate) adjusted_reason: String,
    pub(crate) adjusted_at: DateTime<Utc>,
}

#[derive(FromRow)]
struct FinishedSessionRow {
    id: Uuid,
    status: String,
    submitted_at: Option<DateTime<Utc>>,
}

#[derive(FromRow)]
struct SessionAnswerRow {
    id: Uuid,
    question_id: Uuid,
    answer: Value,
    score: Option<f64>,
    graded_at: Option<DateTime<Utc>>,
}

async fn load_session_answers(
    tx: &mut Transaction<'_, Postgres>,
    session_id: Uuid,
) -> Result<Vec<ExamAnswerForScoring>, ExamError> {
    let raw: Vec<SessionAnswerRow> = sqlx::query_as(
        "SELECT id, question_id, answer, score, graded_at
         FROM exam_answers WHERE session_id = $1 ORDER BY id ASC",
    )
    .bind(session_id)
    .fetch_all(&mut **tx)
    .await?;
    raw.into_iter()
        .map(|row| {
            let payload: AnswerPayload = serde_json::from_value(row.answer).map_err(|err| {
                ExamError::internal(format!("corrupt exam answer payload: {err}"))
            })?;
            Ok(ExamAnswerForScoring {
                id: row.id,
                question_id: row.question_id,
                answer: payload,
                score: row.score,
                graded_at: row.graded_at,
            })
        })
        .collect()
}

fn next_session_state(
    session: &FinishedSessionRow,
    pending_manual: usize,
    now: DateTime<Utc>,
) -> (&str, Option<DateTime<Utc>>) {
    if pending_manual == 0 {
        ("GRADED", Some(now))
    } else if session.status == "GRADED" {
        let fallback = if session.submitted_at.is_some() {
            "SUBMITTED"
        } else {
            "EXPIRED"
        };
        (fallback, None)
    } else {
        (session.status.as_str(), None)
    }
}

async fn rescore_one_session(
    tx: &mut Transaction<'_, Postgres>,
    sources: &[PaperSource],
    session: &FinishedSessionRow,
    now: DateTime<Utc>,
) -> Result<(), ExamError> {
    let answers = load_session_answers(tx, session.id).await?;
    let result = compute_session_result(sources, &answers);
    for scored in &result.scores {
        sqlx::query("UPDATE exam_answers SET score = $1, updated_at = NOW() WHERE id = $2")
            .bind(scored.score)
            .bind(scored.answer_id)
            .execute(&mut **tx)
            .await?;
    }
    let (next_status, next_graded_at) = next_session_state(session, result.pending_manual, now);
    sqlx::query(
        "UPDATE exam_sessions
         SET raw_score = $1, max_score = $2, status = $3, graded_at = $4, updated_at = NOW()
         WHERE id = $5",
    )
    .bind(result.raw_score)
    .bind(result.max_score)
    .bind(next_status)
    .bind(next_graded_at)
    .bind(session.id)
    .execute(&mut **tx)
    .await?;
    sqlx::query(
        "UPDATE score_publications
         SET status = 'PENDING', attempts = 0, permanent_failures = 0,
             last_error = NULL, last_attempt_at = NULL, sent_at = NULL, updated_at = NOW()
         WHERE session_id = $1",
    )
    .bind(session.id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn adjust_item_key_and_rescore(
    pool: &PgPool,
    adj: &ItemKeyAdjustment,
) -> Result<usize, ExamError> {
    let mut tx = pool.begin().await?;
    sqlx::query(
        "UPDATE exam_package_items
         SET resolution = $1, override_content = $2, adjusted_by_id = $3,
             adjusted_reason = $4, adjusted_at = $5
         WHERE package_id = $6 AND question_id = $7",
    )
    .bind(adj.resolution.as_str())
    .bind(&adj.override_content)
    .bind(adj.adjusted_by_id)
    .bind(&adj.adjusted_reason)
    .bind(adj.adjusted_at)
    .bind(adj.package_id)
    .bind(adj.question_id)
    .execute(&mut *tx)
    .await?;
    let sources = load_paper_sources(&mut *tx, adj.package_id).await?;
    let sessions: Vec<FinishedSessionRow> = sqlx::query_as(
        "SELECT s.id, s.status, s.submitted_at
         FROM exam_sessions s
         JOIN exam_schedules sc ON sc.id = s.schedule_id
         WHERE sc.package_id = $1 AND s.status IN ('SUBMITTED', 'EXPIRED', 'GRADED')
         ORDER BY s.id ASC
         FOR UPDATE OF s",
    )
    .bind(adj.package_id)
    .fetch_all(&mut *tx)
    .await?;
    for session in &sessions {
        rescore_one_session(&mut tx, &sources, session, adj.adjusted_at).await?;
    }
    tx.commit().await?;
    Ok(sessions.len())
}
