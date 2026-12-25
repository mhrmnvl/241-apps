use jiff::Timestamp;
use platform_core::error::AppError;
use serde_json::Value;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::exam_sessions::domain::{
    ExamAnswerRecord, ExamSession, ExamSessionStatus, SessionAuditAction, session_status_str,
};
use crate::modules::questions::ScoredAnswer;

use super::{
    ANSWER_COLS, AnswerRow, SESSION_COLS, SessionAuditInsert, SessionRow, insert_session_audit_tx,
};

pub(crate) struct SessionClosure {
    pub status: ExamSessionStatus,
    pub submitted_at: Option<Timestamp>,
    pub graded_at: Option<Timestamp>,
    pub raw_score: f64,
    pub max_score: f64,
    pub scores: Vec<ScoredAnswer>,
    pub publish: bool,
}

pub(crate) struct SessionCloseAudit {
    pub action: SessionAuditAction,
    pub actor_id: Uuid,
    pub reason: String,
    pub metadata: Value,
}

async fn update_scores_tx(
    tx: &mut Transaction<'_, Postgres>,
    scores: &[ScoredAnswer],
) -> Result<(), AppError> {
    if scores.is_empty() {
        return Ok(());
    }
    let ids: Vec<Uuid> = scores.iter().map(|s| s.answer_id).collect();
    let vals: Vec<Option<f64>> = scores.iter().map(|s| s.score).collect();
    sqlx::query(
        "UPDATE exam_answers a
         SET score = u.score, updated_at = now()
         FROM UNNEST($1::uuid[], $2::float8[]) AS u(id, score)
         WHERE a.id = u.id",
    )
    .bind(&ids)
    .bind(&vals)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn load_tx_answers(
    tx: &mut Transaction<'_, Postgres>,
    session_id: Uuid,
) -> Result<Vec<ExamAnswerRecord>, AppError> {
    let ans_sql = format!(
        "SELECT {ANSWER_COLS} FROM exam_answers WHERE session_id = $1 ORDER BY created_at ASC, id ASC"
    );
    let raw_answers: Vec<AnswerRow> = sqlx::query_as(sqlx::AssertSqlSafe(ans_sql))
        .bind(session_id)
        .fetch_all(&mut **tx)
        .await?;
    raw_answers.into_iter().map(TryInto::try_into).collect()
}

async fn apply_closure_tx(
    tx: &mut Transaction<'_, Postgres>,
    current: &ExamSession,
    closure: &SessionClosure,
    audit: Option<&SessionCloseAudit>,
) -> Result<ExamSession, AppError> {
    let update_sql = format!(
        "UPDATE exam_sessions
         SET status = $2, submitted_at = $3, graded_at = $4, raw_score = $5,
             max_score = $6, updated_at = now()
         WHERE id = $1
         RETURNING {SESSION_COLS}"
    );
    let updated: SessionRow = sqlx::query_as(sqlx::AssertSqlSafe(update_sql))
        .bind(current.id)
        .bind(session_status_str(closure.status))
        .bind((closure.submitted_at).map(jiff_sqlx::Timestamp::from))
        .bind((closure.graded_at).map(jiff_sqlx::Timestamp::from))
        .bind(closure.raw_score)
        .bind(closure.max_score)
        .fetch_one(&mut **tx)
        .await?;
    if let Some(entry) = audit {
        insert_session_audit_tx(
            tx,
            &SessionAuditInsert {
                session_id: current.id,
                room_id: current.room_id,
                schedule_id: current.schedule_id,
                action: entry.action.as_str(),
                actor_id: entry.actor_id,
                reason: &entry.reason,
                metadata: &entry.metadata,
            },
        )
        .await?;
    }
    if closure.status == ExamSessionStatus::Graded && closure.publish {
        sqlx::query(
            "INSERT INTO score_publications (session_id)
             VALUES ($1)
             ON CONFLICT (session_id) DO NOTHING",
        )
        .bind(current.id)
        .execute(&mut **tx)
        .await?;
    }
    update_scores_tx(tx, &closure.scores).await?;
    updated.try_into()
}

pub(crate) async fn close_session_atomic<F>(
    pool: &PgPool,
    session_id: Uuid,
    build: F,
    audit: Option<&SessionCloseAudit>,
) -> Result<Option<ExamSession>, AppError>
where
    F: FnOnce(&[ExamAnswerRecord]) -> SessionClosure,
{
    let mut tx = pool.begin().await?;
    let lock_sql = format!("SELECT {SESSION_COLS} FROM exam_sessions WHERE id = $1 FOR UPDATE");
    let current_row: Option<SessionRow> = sqlx::query_as(sqlx::AssertSqlSafe(lock_sql))
        .bind(session_id)
        .fetch_optional(&mut *tx)
        .await?;
    let Some(current_row) = current_row else {
        return Ok(None);
    };
    let current: ExamSession = current_row.try_into()?;
    if current.status != ExamSessionStatus::InProgress {
        return Ok(None);
    }
    let answers = load_tx_answers(&mut tx, session_id).await?;
    let closure = build(&answers);
    let updated = apply_closure_tx(&mut tx, &current, &closure, audit).await?;
    tx.commit().await?;
    Ok(Some(updated))
}
