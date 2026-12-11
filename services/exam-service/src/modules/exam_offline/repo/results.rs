use chrono::{DateTime, Utc};
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_offline::domain::{
    OfflinePublicationStatus, OfflineResult, PublicationEdit, publication_after_edit,
};

use super::{OfflineResultRow, RESULT_COLS};

pub(crate) struct OfflineScoreWrite {
    pub(crate) schedule_id: Uuid,
    pub(crate) student_id: Uuid,
    pub(crate) raw_score: Option<f64>,
    pub(crate) note: Option<String>,
    pub(crate) entered_by_id: Uuid,
    pub(crate) entered_at: DateTime<Utc>,
}

pub(crate) async fn list_by_schedules(
    pool: &PgPool,
    schedule_ids: &[Uuid],
) -> Result<Vec<OfflineResult>, ExamError> {
    if schedule_ids.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!(
        "SELECT {RESULT_COLS}
         FROM exam_offline_results
         WHERE schedule_id = ANY($1)
         ORDER BY schedule_id ASC, id ASC"
    );
    let rows: Vec<OfflineResultRow> = sqlx::query_as(&sql)
        .bind(schedule_ids)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(TryInto::try_into).collect()
}

async fn upsert_result_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &OfflineScoreWrite,
    note: &str,
    pub_edit: PublicationEdit,
) -> Result<OfflineResult, ExamError> {
    let reset_pub = pub_edit != PublicationEdit::Keep;
    let pub_status = match pub_edit {
        PublicationEdit::Requeue => Some(OfflinePublicationStatus::Pending.as_str()),
        PublicationEdit::Keep | PublicationEdit::Clear => None,
    };
    let sql = format!(
        "INSERT INTO exam_offline_results
         (schedule_id, student_id, raw_score, note, entered_by_id, entered_at,
          publication_status, publication_attempts, publication_error, last_attempt_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, 0, NULL, NULL)
         ON CONFLICT (schedule_id, student_id) DO UPDATE SET
             raw_score = EXCLUDED.raw_score,
             note = EXCLUDED.note,
             entered_by_id = EXCLUDED.entered_by_id,
             entered_at = EXCLUDED.entered_at,
             publication_status = CASE WHEN $8 THEN $7 ELSE exam_offline_results.publication_status END,
             publication_attempts = CASE WHEN $8 THEN 0 ELSE exam_offline_results.publication_attempts END,
             publication_error = CASE WHEN $8 THEN NULL ELSE exam_offline_results.publication_error END,
             last_attempt_at = CASE WHEN $8 THEN NULL ELSE exam_offline_results.last_attempt_at END,
             updated_at = NOW()
         RETURNING {RESULT_COLS}"
    );
    let row: OfflineResultRow = sqlx::query_as(&sql)
        .bind(input.schedule_id)
        .bind(input.student_id)
        .bind(input.raw_score)
        .bind(note)
        .bind(input.entered_by_id)
        .bind(input.entered_at)
        .bind(pub_status)
        .bind(reset_pub)
        .fetch_one(&mut **tx)
        .await?;
    row.try_into()
}

pub(crate) async fn save_offline_result_atomic(
    pool: &PgPool,
    input: &OfflineScoreWrite,
) -> Result<OfflineResult, ExamError> {
    let mut tx = pool.begin().await?;
    let lock_sql = format!(
        "SELECT {RESULT_COLS}
         FROM exam_offline_results
         WHERE schedule_id = $1 AND student_id = $2
         FOR UPDATE"
    );
    let existing_row: Option<OfflineResultRow> = sqlx::query_as(&lock_sql)
        .bind(input.schedule_id)
        .bind(input.student_id)
        .fetch_optional(&mut *tx)
        .await?;
    let existing: Option<OfflineResult> = existing_row.map(TryInto::try_into).transpose()?;
    if input.raw_score.is_none()
        && existing.as_ref().and_then(|e| e.publication_status)
            == Some(OfflinePublicationStatus::Sent)
    {
        return Err(ExamError::conflict(
            "OFFLINE_SCORE_PUBLISHED",
            "Nilai sudah terkirim; ganti dengan nilai baru",
        ));
    }
    let note = match input.note.as_deref() {
        Some(n) => n.to_owned(),
        None => existing
            .as_ref()
            .map_or_else(String::new, |e| e.note.clone()),
    };
    let pub_patch = publication_after_edit(
        existing.as_ref().and_then(|e| e.raw_score),
        existing.as_ref().and_then(|e| e.publication_status),
        input.raw_score,
    );
    let saved = upsert_result_tx(&mut tx, input, &note, pub_patch).await?;
    tx.commit().await?;
    Ok(saved)
}
