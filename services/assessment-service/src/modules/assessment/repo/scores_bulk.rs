use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::PgPool;
use uuid::Uuid;

use super::scores::{StudentScoreRow, find_score_by_id};

#[derive(Debug, Clone)]
pub(crate) struct BulkUpsertRecord {
    pub enrollment_id: Uuid,
    pub score: Option<f64>,
    pub adjusted_score: PatchField<f64>,
    pub note: PatchField<String>,
}

pub(crate) enum ExistingScoreState {
    Missing,
    Active,
    SoftDeleted(Uuid),
}

pub(crate) async fn find_existing_pair(
    pool: &PgPool,
    enrollment_id: Uuid,
    assessment_item_id: Uuid,
) -> Result<ExistingScoreState, AppError> {
    let row: Option<(Uuid, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT id, deleted_at FROM student_scores \
         WHERE enrollment_id = $1 AND assessment_item_id = $2",
    )
    .bind(enrollment_id)
    .bind(assessment_item_id)
    .fetch_optional(pool)
    .await?;
    Ok(match row {
        None => ExistingScoreState::Missing,
        Some((_, None)) => ExistingScoreState::Active,
        Some((id, Some(_))) => ExistingScoreState::SoftDeleted(id),
    })
}

pub(crate) async fn insert_score(
    pool: &PgPool,
    enrollment_id: Uuid,
    assessment_item_id: Uuid,
    score: Option<f64>,
    note: Option<&str>,
) -> Result<StudentScoreRow, AppError> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO student_scores (enrollment_id, assessment_item_id, score, note) \
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(enrollment_id)
    .bind(assessment_item_id)
    .bind(score)
    .bind(note)
    .fetch_one(pool)
    .await?;
    find_score_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::internal("failed to load created student score"))
}

pub(crate) async fn restore_score(
    pool: &PgPool,
    id: Uuid,
    score: Option<f64>,
    note: Option<&str>,
) -> Result<StudentScoreRow, AppError> {
    sqlx::query(
        "UPDATE student_scores \
         SET score = $2, note = $3, deleted_at = NULL, updated_at = NOW() \
         WHERE id = $1",
    )
    .bind(id)
    .bind(score)
    .bind(note)
    .execute(pool)
    .await?;
    find_score_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::internal("failed to load restored student score"))
}

pub(crate) async fn update_score(
    pool: &PgPool,
    id: Uuid,
    score: PatchField<f64>,
    note: PatchField<String>,
) -> Result<Option<StudentScoreRow>, AppError> {
    let (score_mode, score_val) = patch_f64_parts(&score);
    let (note_mode, note_val) = patch_str_parts(note);
    if score_mode == 0 && note_mode == 0 {
        return find_score_by_id(pool, id).await;
    }
    let affected = sqlx::query(
        "UPDATE student_scores SET \
         score = CASE WHEN $2 = 1 THEN $3 WHEN $2 = 2 THEN NULL ELSE score END, \
         note = CASE WHEN $4 = 1 THEN $5 WHEN $4 = 2 THEN NULL ELSE note END, \
         updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(score_mode)
    .bind(score_val)
    .bind(note_mode)
    .bind(note_val)
    .execute(pool)
    .await?;
    if affected.rows_affected() == 0 {
        return Ok(None);
    }
    find_score_by_id(pool, id).await
}

pub(crate) async fn soft_delete_score(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let res = sqlx::query(
        "UPDATE student_scores SET deleted_at = NOW(), updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?;
    Ok(res.rows_affected() > 0)
}

pub(crate) async fn bulk_upsert_scores_tx(
    pool: &PgPool,
    assessment_item_id: Uuid,
    records: &[BulkUpsertRecord],
    corrected_by_id: Option<Uuid>,
    adjusted_by_id: Option<Uuid>,
) -> Result<i64, AppError> {
    let mut tx = pool.begin().await?;
    for record in records {
        let (adj_mode, adj_val) = patch_f64_parts(&record.adjusted_score);
        let (note_mode, note_val) = patch_str_parts(record.note.clone());
        sqlx::query(
            "INSERT INTO student_scores \
             (enrollment_id, assessment_item_id, score, adjusted_score, adjusted_by_id, adjusted_at, note, corrected_by_id, corrected_at, updated_at) \
             VALUES ($1, $2, $3, \
                 CASE WHEN $4 = 1 THEN $5 ELSE NULL END, \
                 CASE WHEN $4 = 1 THEN $6 ELSE NULL END, \
                 CASE WHEN $4 = 1 THEN NOW() ELSE NULL END, \
                 CASE WHEN $7 = 1 THEN $8 ELSE NULL END, \
                 $9, CASE WHEN $9 IS NOT NULL THEN NOW() ELSE NULL END, NOW()) \
             ON CONFLICT (enrollment_id, assessment_item_id) DO UPDATE SET \
                 score = COALESCE($3, student_scores.score), \
                 adjusted_score = CASE WHEN $4 = 1 THEN $5 WHEN $4 = 2 THEN NULL ELSE student_scores.adjusted_score END, \
                 adjusted_by_id = CASE WHEN $4 = 1 THEN $6 WHEN $4 = 2 THEN NULL ELSE student_scores.adjusted_by_id END, \
                 adjusted_at = CASE WHEN $4 = 1 THEN NOW() WHEN $4 = 2 THEN NULL ELSE student_scores.adjusted_at END, \
                 note = CASE WHEN $7 = 1 THEN $8 WHEN $7 = 2 THEN NULL ELSE student_scores.note END, \
                 corrected_by_id = $9, \
                 corrected_at = CASE WHEN $9 IS NOT NULL THEN NOW() ELSE NULL END, \
                 deleted_at = NULL, \
                 updated_at = NOW()",
        )
        .bind(record.enrollment_id)
        .bind(assessment_item_id)
        .bind(record.score)
        .bind(adj_mode)
        .bind(adj_val)
        .bind(adjusted_by_id)
        .bind(note_mode)
        .bind(note_val)
        .bind(corrected_by_id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(i64::try_from(records.len()).unwrap_or(i64::MAX))
}

fn patch_f64_parts(field: &PatchField<f64>) -> (i16, Option<f64>) {
    match *field {
        PatchField::Unchanged => (0, None),
        PatchField::Set(v) => (1, Some(v)),
        PatchField::Clear => (2, None),
    }
}

fn patch_str_parts(field: PatchField<String>) -> (i16, Option<String>) {
    match field {
        PatchField::Unchanged => (0, None),
        PatchField::Set(v) => (1, Some(v)),
        PatchField::Clear => (2, None),
    }
}
