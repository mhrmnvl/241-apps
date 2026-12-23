use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::ScoreRow;
use super::rules::deleted_score;

#[derive(sqlx::FromRow)]
pub(super) struct TargetItem {
    pub(super) max_score: f64,
    pub(super) is_final_override: bool,
    pub(super) exam_event_id: Option<Uuid>,
}

#[derive(Default, sqlx::FromRow)]
pub(super) struct StoredScore {
    pub(super) enrollment_id: Uuid,
    pub(super) score: Option<f64>,
    pub(super) adjusted_score: Option<f64>,
    pub(super) adjusted_by_id: Option<Uuid>,
    pub(super) note: Option<String>,
    pub(super) corrected_by_id: Option<Uuid>,
    pub(super) is_adjusted: bool,
    pub(super) is_deleted: bool,
}

pub(super) struct NextScore {
    pub(super) score: Option<f64>,
    pub(super) adjusted_score: Option<f64>,
    pub(super) adjusted_by_id: Option<Uuid>,
    pub(super) adjustment_changed: bool,
    pub(super) note: Option<String>,
    pub(super) corrected_by_id: Option<Uuid>,
    pub(super) correction_changed: bool,
}

pub(super) async fn load_item_tx(
    tx: &mut Transaction<'_, Postgres>,
    item_id: Uuid,
) -> Result<TargetItem, AppError> {
    sqlx::query_as::<_, TargetItem>(
        "SELECT max_score, is_final_override, exam_event_id \
         FROM assessment_items \
         WHERE id = $1 AND deleted_at IS NULL \
         FOR SHARE",
    )
    .bind(item_id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or_else(|| AppError::not_found("Komponen penilaian tidak ditemukan"))
}

pub(super) async fn load_stored_tx(
    tx: &mut Transaction<'_, Postgres>,
    item_id: Uuid,
    rows: &[ScoreRow],
) -> Result<HashMap<Uuid, StoredScore>, AppError> {
    let ids: Vec<Uuid> = rows.iter().map(|row| row.enrollment_id).collect();
    let stored = sqlx::query_as::<_, StoredScore>(
        "SELECT enrollment_id, score, adjusted_score, adjusted_by_id, NULLIF(note, '') AS note, \
                corrected_by_id, (adjusted_score IS NOT NULL OR adjusted_by_id IS NOT NULL \
                 OR adjusted_at IS NOT NULL) AS is_adjusted, \
                (deleted_at IS NOT NULL) AS is_deleted \
         FROM student_scores \
         WHERE assessment_item_id = $1 AND enrollment_id = ANY($2) \
         ORDER BY enrollment_id \
         FOR UPDATE",
    )
    .bind(item_id)
    .bind(ids)
    .fetch_all(&mut **tx)
    .await?;
    Ok(stored
        .into_iter()
        .map(|score| (score.enrollment_id, score))
        .collect())
}

pub(super) async fn store_tx(
    tx: &mut Transaction<'_, Postgres>,
    item_id: Uuid,
    enrollment_id: Uuid,
    next: &NextScore,
) -> Result<(), AppError> {
    let stored = sqlx::query(
        "INSERT INTO student_scores \
         (enrollment_id, assessment_item_id, score, adjusted_score, adjusted_by_id, adjusted_at, \
          note, corrected_by_id, corrected_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, \
             CASE WHEN $6 AND $4 IS NOT NULL THEN NOW() END, \
             $7, $8, CASE WHEN $9 THEN NOW() END, NOW()) \
         ON CONFLICT (enrollment_id, assessment_item_id) DO UPDATE SET \
             score = EXCLUDED.score, \
             adjusted_score = EXCLUDED.adjusted_score, \
             adjusted_by_id = EXCLUDED.adjusted_by_id, \
             adjusted_at = CASE WHEN $6 THEN EXCLUDED.adjusted_at \
                 ELSE student_scores.adjusted_at END, \
             note = EXCLUDED.note, \
             corrected_by_id = EXCLUDED.corrected_by_id, \
             corrected_at = CASE WHEN $9 THEN EXCLUDED.corrected_at \
                 ELSE student_scores.corrected_at END, \
             updated_at = NOW() \
         WHERE student_scores.deleted_at IS NULL",
    )
    .bind(enrollment_id)
    .bind(item_id)
    .bind(next.score)
    .bind(next.adjusted_score)
    .bind(next.adjusted_by_id)
    .bind(next.adjustment_changed)
    .bind(&next.note)
    .bind(next.corrected_by_id)
    .bind(next.correction_changed)
    .execute(&mut **tx)
    .await?;
    if stored.rows_affected() == 0 {
        return Err(deleted_score());
    }
    Ok(())
}
