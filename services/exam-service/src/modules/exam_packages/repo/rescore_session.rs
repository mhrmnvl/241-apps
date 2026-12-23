use std::collections::HashMap;

use platform_core::error::AppError;
use jiff::{SignedDuration, Timestamp};
use serde_json::Value;
use sqlx::{FromRow, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::questions::{
    AnswerPayload, ExamAnswerForScoring, PaperSource, ScoredAnswer, compute_session_result,
};

#[derive(FromRow)]
pub(super) struct FinishedSessionRow {
    pub(super) id: Uuid,
    pub(super) status: String,
    pub(super) submitted_at: Option<jiff_sqlx::Timestamp>,
    pub(super) graded_at: Option<jiff_sqlx::Timestamp>,
}

#[derive(FromRow)]
struct SessionAnswerRow {
    id: Uuid,
    question_id: Uuid,
    answer: Value,
    score: Option<f64>,
    graded_at: Option<jiff_sqlx::Timestamp>,
}

fn monotonic_timestamp(requested: Timestamp, previous: Option<Timestamp>) -> Timestamp {
    let truncated = crate::shared::trunc_micros(requested);
    match previous.map(crate::shared::trunc_micros) {
        Some(prev) if truncated <= prev => prev + SignedDuration::from_micros(1),
        _ => truncated,
    }
}

async fn load_session_answers(
    tx: &mut Transaction<'_, Postgres>,
    session_id: Uuid,
) -> Result<Vec<ExamAnswerForScoring>, AppError> {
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
                AppError::internal(format!("corrupt exam answer payload: {err}"))
            })?;
            Ok(ExamAnswerForScoring {
                id: row.id,
                question_id: row.question_id,
                answer: payload,
                score: row.score,
                graded_at: row.graded_at.map(jiff_sqlx::Timestamp::to_jiff),
            })
        })
        .collect()
}

fn next_session_state(
    session: &FinishedSessionRow,
    pending_manual: usize,
    now: Timestamp,
) -> (&str, Option<Timestamp>) {
    if pending_manual == 0 {
        (
            "GRADED",
            Some(monotonic_timestamp(
                now,
                session.graded_at.map(jiff_sqlx::Timestamp::to_jiff),
            )),
        )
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

async fn update_session_answer_scores(
    tx: &mut Transaction<'_, Postgres>,
    answers: &[ExamAnswerForScoring],
    scores: &[ScoredAnswer],
) -> Result<(), AppError> {
    let existing: HashMap<Uuid, Option<f64>> = answers.iter().map(|a| (a.id, a.score)).collect();
    let mut ids = Vec::new();
    let mut next_scores: Vec<Option<f64>> = Vec::new();
    for scored in scores {
        let changed = existing
            .get(&scored.answer_id)
            .is_none_or(|&prev| prev != scored.score);
        if changed {
            ids.push(scored.answer_id);
            next_scores.push(scored.score);
        }
    }
    if ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        "UPDATE exam_answers a
         SET score = u.score, updated_at = NOW()
         FROM UNNEST($1::uuid[], $2::float8[]) AS u(id, score)
         WHERE a.id = u.id AND a.score IS DISTINCT FROM u.score",
    )
    .bind(&ids)
    .bind(&next_scores)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn sync_score_publication(
    tx: &mut Transaction<'_, Postgres>,
    session: &FinishedSessionRow,
    has_answers: bool,
    next_graded_at: Option<Timestamp>,
) -> Result<(), AppError> {
    let Some(ts) = next_graded_at else {
        sqlx::query("DELETE FROM score_publications WHERE session_id = $1")
            .bind(session.id)
            .execute(&mut **tx)
            .await?;
        return Ok(());
    };
    if session.submitted_at.is_some() || has_answers {
        sqlx::query(
            "INSERT INTO score_publications
             (id, session_id, status, attempts, permanent_failures, last_error, last_attempt_at, sent_at, created_at, updated_at)
             VALUES ($1, $2, 'PENDING', 0, 0, NULL, NULL, NULL, $3, $3)
             ON CONFLICT (session_id) DO UPDATE SET
                 status = 'PENDING',
                 attempts = 0,
                 permanent_failures = 0,
                 last_error = NULL,
                 last_attempt_at = NULL,
                 sent_at = NULL,
                 updated_at = $3",
        )
        .bind(Uuid::new_v4())
        .bind(session.id)
        .bind(jiff_sqlx::Timestamp::from(ts))
        .execute(&mut **tx)
        .await?;
    } else {
        sqlx::query(
            "UPDATE score_publications
             SET status = 'PENDING', attempts = 0, permanent_failures = 0,
                 last_error = NULL, last_attempt_at = NULL, sent_at = NULL, updated_at = $2
             WHERE session_id = $1",
        )
        .bind(session.id)
        .bind(jiff_sqlx::Timestamp::from(ts))
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

pub(super) async fn rescore_one_session(
    tx: &mut Transaction<'_, Postgres>,
    sources: &[PaperSource],
    session: &FinishedSessionRow,
    now: Timestamp,
) -> Result<(), AppError> {
    let answers = load_session_answers(tx, session.id).await?;
    let result = compute_session_result(sources, &answers);
    update_session_answer_scores(tx, &answers, &result.scores).await?;
    let (next_status, next_graded_at) = next_session_state(session, result.pending_manual, now);
    sqlx::query(
        "UPDATE exam_sessions
         SET raw_score = $1, max_score = $2, status = $3, graded_at = $4, updated_at = NOW()
         WHERE id = $5",
    )
    .bind(result.raw_score)
    .bind(result.max_score)
    .bind(next_status)
    .bind((next_graded_at).map(jiff_sqlx::Timestamp::from))
    .bind(session.id)
    .execute(&mut **tx)
    .await?;
    sync_score_publication(tx, session, !answers.is_empty(), next_graded_at).await?;
    Ok(())
}
