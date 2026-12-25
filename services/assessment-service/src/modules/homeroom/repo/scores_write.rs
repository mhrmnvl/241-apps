use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::types::Json;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::assessment::score_writer::{ScoreRow, ScoreSource, write_scores_tx};
use crate::modules::homeroom::domain_final::MANUAL_SCORE_ITEM_NAME;
use crate::shared::classroom_lock::{ClassScope, ensure_class_unlocked_tx};
use crate::shared::grading::SubmissionWeight;
use crate::shared::submission_rows::SubmittedScoreRow;
use crate::shared::types::AssessmentType;

#[derive(sqlx::FromRow)]
struct WeightRow {
    #[sqlx(rename = "type")]
    assessment_type: String,
    weight: f64,
}

pub(crate) async fn load_weights_for_assignment(
    pool: &PgPool,
    teaching_assignment_id: Uuid,
) -> Result<Vec<SubmissionWeight>, AppError> {
    let rows = sqlx::query_as::<_, WeightRow>(
        "SELECT type, weight \
         FROM assessment_weights \
         WHERE teaching_assignment_id = $1 \
         ORDER BY type ASC",
    )
    .bind(teaching_assignment_id)
    .fetch_all(pool)
    .await?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(SubmissionWeight {
            assessment_type: AssessmentType::from_db(&row.assessment_type)?,
            weight: row.weight,
        });
    }
    Ok(out)
}

async fn find_or_create_final_item_tx(
    tx: &mut Transaction<'_, Postgres>,
    teaching_assignment_id: Uuid,
    create: bool,
) -> Result<Option<Uuid>, AppError> {
    let existing: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM assessment_items \
         WHERE teaching_assignment_id = $1 AND is_final_override = TRUE AND deleted_at IS NULL \
         ORDER BY id ASC LIMIT 1",
    )
    .bind(teaching_assignment_id)
    .fetch_optional(&mut **tx)
    .await?;
    if existing.is_some() || !create {
        return Ok(existing);
    }
    Ok(sqlx::query_scalar(
        "INSERT INTO assessment_items \
         (teaching_assignment_id, name, type, weight, max_score, material, kktp, is_final_override) \
         VALUES ($1, $2, 'FINAL', 1, 100, NULL, NULL, TRUE) \
         RETURNING id",
    )
    .bind(teaching_assignment_id)
    .bind(MANUAL_SCORE_ITEM_NAME)
    .fetch_optional(&mut **tx)
    .await?)
}

pub(crate) async fn save_manual_scores_tx(
    pool: &PgPool,
    class: &ClassScope,
    teaching_assignment_id: Uuid,
    rows: &[ScoreRow],
    actor_id: Uuid,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    ensure_class_unlocked_tx(&mut tx, class).await?;
    let sets_a_score = rows.iter().any(|row| row.score.value().is_some());
    let item = find_or_create_final_item_tx(&mut tx, teaching_assignment_id, sets_a_score).await?;
    if let Some(item_id) = item {
        write_scores_tx(
            &mut tx,
            class,
            item_id,
            ScoreSource::ManualFinal,
            Some(actor_id),
            rows,
        )
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

pub(crate) async fn create_submission(
    pool: &PgPool,
    class: &ClassScope,
    teaching_assignment_id: Uuid,
    submitted_by_id: Uuid,
    weights: &[SubmissionWeight],
    rows: &[SubmittedScoreRow],
) -> Result<Timestamp, AppError> {
    let mut tx = pool.begin().await?;
    ensure_class_unlocked_tx(&mut tx, class).await?;
    let submitted_at: jiff_sqlx::Timestamp = sqlx::query_scalar(
        "INSERT INTO score_submissions \
         (teaching_assignment_id, submitted_by_id, weights, rows) \
         VALUES ($1, $2, $3, $4) \
         RETURNING submitted_at",
    )
    .bind(teaching_assignment_id)
    .bind(submitted_by_id)
    .bind(Json(weights))
    .bind(Json(rows))
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(submitted_at.to_jiff())
}
