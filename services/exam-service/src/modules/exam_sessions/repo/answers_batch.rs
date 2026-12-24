use std::collections::HashMap;

use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::exam_sessions::domain::ExamAnswerRecord;

use super::answers::{SaveAnswerItem, upsert_answer_tx};

#[derive(Debug, Clone, Default)]
pub(crate) struct SessionTelemetryUpdate {
    pub now: Timestamp,
    pub unsynced_count: Option<i32>,
    pub battery_level: Option<i32>,
    pub is_charging: Option<bool>,
    pub dnd_granted: Option<bool>,
    pub lock_task_active: Option<bool>,
    pub battery_unrestricted: Option<bool>,
}

pub(crate) struct SkippedBatchItem {
    pub question_id: Uuid,
    pub client_id: String,
}

pub(crate) struct SaveBatchRepoResult {
    pub saved: Vec<ExamAnswerRecord>,
    pub skipped: Vec<SkippedBatchItem>,
    pub total_confirmed_count: i64,
}

async fn update_telemetry_tx(
    tx: &mut Transaction<'_, Postgres>,
    session_id: Uuid,
    total: i64,
    telemetry: &SessionTelemetryUpdate,
) -> Result<(), AppError> {
    let synced = i32::try_from(total).unwrap_or(i32::MAX);
    sqlx::query(
        "UPDATE exam_sessions
         SET synced_answer_count = $2,
             unsynced_count = COALESCE($3, unsynced_count),
             last_battery_level = COALESCE($4, last_battery_level),
             is_charging = COALESCE($5, is_charging),
             dnd_granted = COALESCE($6, dnd_granted),
             lock_task_active = COALESCE($7, lock_task_active),
             battery_unrestricted = COALESCE($8, battery_unrestricted),
             last_seen_at = $9,
             updated_at = now()
         WHERE id = $1",
    )
    .bind(session_id)
    .bind(synced)
    .bind(telemetry.unsynced_count)
    .bind(telemetry.battery_level)
    .bind(telemetry.is_charging)
    .bind(telemetry.dnd_granted)
    .bind(telemetry.lock_task_active)
    .bind(telemetry.battery_unrestricted)
    .bind(jiff_sqlx::Timestamp::from(telemetry.now))
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn apply_batch_items_tx(
    tx: &mut Transaction<'_, Postgres>,
    session_id: Uuid,
    items: &[SaveAnswerItem],
) -> Result<(Vec<ExamAnswerRecord>, Vec<SkippedBatchItem>), AppError> {
    let client_ids: Vec<&str> = items.iter().map(|i| i.client_id.as_str()).collect();
    let bound: Vec<(String, Uuid)> = sqlx::query_as(
        "SELECT client_id, question_id FROM exam_answers
         WHERE session_id = $1 AND client_id = ANY($2)",
    )
    .bind(session_id)
    .bind(&client_ids)
    .fetch_all(&mut **tx)
    .await?;
    let mut owner: HashMap<String, Uuid> = bound.into_iter().collect();
    let mut saved = Vec::with_capacity(items.len());
    let mut skipped = Vec::new();
    for item in items {
        if owner
            .get(&item.client_id)
            .is_some_and(|&qid| qid != item.question_id)
        {
            skipped.push(SkippedBatchItem {
                question_id: item.question_id,
                client_id: item.client_id.clone(),
            });
            continue;
        }
        owner.insert(item.client_id.clone(), item.question_id);
        let row = upsert_answer_tx(tx, session_id, item).await?;
        saved.push(row.try_into()?);
    }
    Ok((saved, skipped))
}

pub(crate) async fn save_answers_batch(
    pool: &PgPool,
    session_id: Uuid,
    items: &[SaveAnswerItem],
    telemetry: &SessionTelemetryUpdate,
) -> Result<SaveBatchRepoResult, AppError> {
    let mut tx = pool.begin().await?;
    let status: Option<String> =
        sqlx::query_scalar("SELECT status FROM exam_sessions WHERE id = $1 FOR UPDATE")
            .bind(session_id)
            .fetch_optional(&mut *tx)
            .await?;
    if status.as_deref() != Some("IN_PROGRESS") {
        let total: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM exam_answers WHERE session_id = $1")
                .bind(session_id)
                .fetch_one(&mut *tx)
                .await?;
        tx.commit().await?;
        return Ok(SaveBatchRepoResult {
            saved: Vec::new(),
            skipped: Vec::new(),
            total_confirmed_count: total,
        });
    }
    let (saved, skipped) = apply_batch_items_tx(&mut tx, session_id, items).await?;
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM exam_answers WHERE session_id = $1")
        .bind(session_id)
        .fetch_one(&mut *tx)
        .await?;
    update_telemetry_tx(&mut tx, session_id, total, telemetry).await?;
    tx.commit().await?;
    Ok(SaveBatchRepoResult {
        saved,
        skipped,
        total_confirmed_count: total,
    })
}
