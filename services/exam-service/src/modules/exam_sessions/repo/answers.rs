use std::collections::HashMap;

use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_sessions::domain::ExamAnswerRecord;
use crate::modules::questions::AnswerPayload;

pub use super::answers_batch::{SessionTelemetryUpdate, save_answers_batch};
use super::{ANSWER_COLS, AnswerRow, is_pg_unique_violation};

pub struct SaveAnswerItem {
    pub question_id: Uuid,
    pub client_id: String,
    pub answer: AnswerPayload,
    pub received_after_deadline: bool,
}

pub async fn find_answer_by_client_id(
    pool: &PgPool,
    session_id: Uuid,
    client_id: &str,
) -> Result<Option<ExamAnswerRecord>, ExamError> {
    let sql =
        format!("SELECT {ANSWER_COLS} FROM exam_answers WHERE session_id = $1 AND client_id = $2");
    let row: Option<AnswerRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(session_id)
        .bind(client_id)
        .fetch_optional(pool)
        .await?;
    row.map(TryInto::try_into).transpose()
}

pub async fn list_answers(
    pool: &PgPool,
    session_id: Uuid,
) -> Result<Vec<ExamAnswerRecord>, ExamError> {
    let sql = format!(
        "SELECT {ANSWER_COLS} FROM exam_answers WHERE session_id = $1 ORDER BY created_at ASC, id ASC"
    );
    let rows: Vec<AnswerRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(session_id)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(TryInto::try_into).collect()
}

pub async fn count_answers(pool: &PgPool, session_id: Uuid) -> Result<i64, ExamError> {
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM exam_answers WHERE session_id = $1")
        .bind(session_id)
        .fetch_one(pool)
        .await?;
    Ok(count)
}

pub async fn count_answers_by_sessions(
    pool: &PgPool,
    session_ids: &[Uuid],
) -> Result<HashMap<Uuid, i64>, ExamError> {
    if session_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<(Uuid, i64)> = sqlx::query_as(
        "SELECT session_id, COUNT(*) FROM exam_answers
         WHERE session_id = ANY($1) GROUP BY session_id",
    )
    .bind(session_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().collect())
}

pub(super) async fn upsert_answer_tx(
    tx: &mut Transaction<'_, Postgres>,
    session_id: Uuid,
    item: &SaveAnswerItem,
) -> Result<AnswerRow, sqlx::Error> {
    let answer_val = serde_json::to_value(&item.answer).unwrap_or(serde_json::Value::Null);
    let sql = format!(
        "INSERT INTO exam_answers (session_id, question_id, answer, client_id, received_after_deadline)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (session_id, question_id) DO UPDATE
         SET answer = EXCLUDED.answer,
             client_id = EXCLUDED.client_id,
             received_after_deadline = EXCLUDED.received_after_deadline,
             score = NULL,
             updated_at = NOW()
         RETURNING {ANSWER_COLS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(session_id)
        .bind(item.question_id)
        .bind(answer_val)
        .bind(&item.client_id)
        .bind(item.received_after_deadline)
        .fetch_one(&mut **tx)
        .await
}

pub async fn upsert_answer(
    pool: &PgPool,
    session_id: Uuid,
    item: &SaveAnswerItem,
) -> Result<Option<ExamAnswerRecord>, ExamError> {
    let mut tx = pool.begin().await?;
    let status: Option<String> =
        sqlx::query_scalar("SELECT status FROM exam_sessions WHERE id = $1 FOR UPDATE")
            .bind(session_id)
            .fetch_optional(&mut *tx)
            .await?;
    if status.as_deref() != Some("IN_PROGRESS") {
        return Ok(None);
    }
    match upsert_answer_tx(&mut tx, session_id, item).await {
        Ok(row) => {
            tx.commit().await?;
            Ok(Some(row.try_into()?))
        }
        Err(err) if is_pg_unique_violation(&err) => {
            tx.rollback().await?;
            if let Some(existing) =
                find_answer_by_client_id(pool, session_id, &item.client_id).await?
            {
                if existing.question_id == item.question_id {
                    return Ok(Some(existing));
                }
                return Err(ExamError::conflict(
                    "CONFLICT",
                    "Client id sudah dipakai untuk soal lain",
                ));
            }
            Err(ExamError::from(err))
        }
        Err(err) => Err(ExamError::from(err)),
    }
}
