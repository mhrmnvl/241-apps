use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use serde_json::json;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_sessions::{
    ExamAnswerRecord, ExamSession, ExamSessionStatus, session_status_str,
};
use crate::modules::questions::{ExamAnswerForScoring, PaperSource, compute_session_result};

use super::{ANSWER_COLS, AnswerRow, SESSION_COLS, SessionRow};

pub(crate) struct GradeAnswerWrite {
    pub(crate) session_id: Uuid,
    pub(crate) question_id: Uuid,
    pub(crate) score: f64,
    pub(crate) note: Option<String>,
    pub(crate) graded_by_id: Uuid,
    pub(crate) at: DateTime<Utc>,
}

async fn upsert_graded_answer_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &GradeAnswerWrite,
) -> Result<ExamAnswerRecord, ExamError> {
    let client_id = format!("paper-{}", input.question_id);
    let sql = format!(
        "INSERT INTO exam_answers
         (session_id, question_id, answer, client_id, score, grade_note, graded_by_id, graded_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         ON CONFLICT (session_id, question_id) DO UPDATE SET
             score = EXCLUDED.score,
             grade_note = EXCLUDED.grade_note,
             graded_by_id = EXCLUDED.graded_by_id,
             graded_at = EXCLUDED.graded_at,
             updated_at = NOW()
         RETURNING {ANSWER_COLS}"
    );
    let row: AnswerRow = sqlx::query_as(&sql)
        .bind(input.session_id)
        .bind(input.question_id)
        .bind(json!({ "text": "" }))
        .bind(client_id)
        .bind(input.score)
        .bind(&input.note)
        .bind(input.graded_by_id)
        .bind(input.at)
        .fetch_one(&mut **tx)
        .await?;
    row.try_into()
}

async fn load_scoring_answers_tx(
    tx: &mut Transaction<'_, Postgres>,
    session_id: Uuid,
) -> Result<Vec<ExamAnswerForScoring>, ExamError> {
    let ans_sql = format!(
        "SELECT {ANSWER_COLS} FROM exam_answers WHERE session_id = $1 ORDER BY created_at ASC, id ASC"
    );
    let raw_answers: Vec<AnswerRow> = sqlx::query_as(&ans_sql)
        .bind(session_id)
        .fetch_all(&mut **tx)
        .await?;
    raw_answers
        .into_iter()
        .map(|row| {
            let rec: ExamAnswerRecord = row.try_into()?;
            Ok(ExamAnswerForScoring {
                id: rec.id,
                question_id: rec.question_id,
                answer: rec.answer,
                score: rec.score,
                graded_at: rec.graded_at,
            })
        })
        .collect()
}

async fn queue_score_publication_tx(
    tx: &mut Transaction<'_, Postgres>,
    session_id: Uuid,
) -> Result<(), ExamError> {
    sqlx::query(
        "INSERT INTO score_publications (session_id)
         VALUES ($1)
         ON CONFLICT (session_id) DO UPDATE SET
             status = 'PENDING',
             attempts = 0,
             permanent_failures = 0,
             last_error = NULL,
             last_attempt_at = NULL,
             sent_at = NULL,
             updated_at = NOW()",
    )
    .bind(session_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn apply_grade(
    pool: &PgPool,
    input: &GradeAnswerWrite,
    sources: &[PaperSource],
) -> Result<Option<(ExamAnswerRecord, ExamSession)>, ExamError> {
    let mut tx = pool.begin().await?;
    let lock_sql = format!("SELECT {SESSION_COLS} FROM exam_sessions WHERE id = $1 FOR UPDATE");
    let current_row: Option<SessionRow> = sqlx::query_as(&lock_sql)
        .bind(input.session_id)
        .fetch_optional(&mut *tx)
        .await?;
    let Some(current_row) = current_row else {
        return Ok(None);
    };
    let current: ExamSession = current_row.try_into()?;
    if current.status == ExamSessionStatus::InProgress {
        return Err(ExamError::Platform(AppError::Conflict {
            code: None,
            message: "Sesi ujian belum selesai".to_owned(),
        }));
    }
    let graded = upsert_graded_answer_tx(&mut tx, input).await?;
    let scoring = load_scoring_answers_tx(&mut tx, input.session_id).await?;
    let result = compute_session_result(sources, &scoring);
    let done = result.pending_manual == 0;
    let next_status = if done {
        ExamSessionStatus::Graded
    } else {
        current.status
    };
    let update_sql = format!(
        "UPDATE exam_sessions
         SET raw_score = $2, max_score = $3, status = $4, graded_at = $5, updated_at = NOW()
         WHERE id = $1
         RETURNING {SESSION_COLS}"
    );
    let updated_row: SessionRow = sqlx::query_as(&update_sql)
        .bind(input.session_id)
        .bind(result.raw_score)
        .bind(result.max_score)
        .bind(session_status_str(next_status))
        .bind(done.then_some(input.at))
        .fetch_one(&mut *tx)
        .await?;
    if done {
        queue_score_publication_tx(&mut tx, input.session_id).await?;
    }
    tx.commit().await?;
    Ok(Some((graded, updated_row.try_into()?)))
}
