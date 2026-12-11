use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::PgPool;
use sqlx::types::Json;
use uuid::Uuid;

use crate::modules::homeroom::domain_final::MANUAL_SCORE_ITEM_NAME;
use crate::modules::homeroom::dtos_final::ManualScoreInput;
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

pub(crate) async fn upsert_manual_scores_tx(
    pool: &PgPool,
    teaching_assignment_id: Uuid,
    scores: &[ManualScoreInput],
    corrected_by_id: Uuid,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let existing_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM assessment_items \
         WHERE teaching_assignment_id = $1 AND is_final_override = TRUE AND deleted_at IS NULL \
         ORDER BY id ASC LIMIT 1",
    )
    .bind(teaching_assignment_id)
    .fetch_optional(&mut *tx)
    .await?;
    let item_id = match existing_id {
        Some(id) => id,
        None => {
            sqlx::query_scalar::<_, Uuid>(
                "INSERT INTO assessment_items \
                 (teaching_assignment_id, name, type, weight, max_score, material, kktp, is_final_override) \
                 VALUES ($1, $2, 'FINAL', 1, 100, NULL, NULL, TRUE) \
                 RETURNING id",
            )
            .bind(teaching_assignment_id)
            .bind(MANUAL_SCORE_ITEM_NAME)
            .fetch_one(&mut *tx)
            .await?
        }
    };
    for entry in scores {
        sqlx::query(
            "INSERT INTO student_scores \
             (enrollment_id, assessment_item_id, score, corrected_by_id, corrected_at, updated_at) \
             VALUES ($1, $2, $3, $4, NOW(), NOW()) \
             ON CONFLICT (enrollment_id, assessment_item_id) DO UPDATE SET \
              score = EXCLUDED.score, \
              adjusted_score = NULL, \
              adjusted_by_id = NULL, \
              adjusted_at = NULL, \
              corrected_by_id = EXCLUDED.corrected_by_id, \
              corrected_at = NOW(), \
              deleted_at = NULL, \
              updated_at = NOW()",
        )
        .bind(entry.enrollment_id)
        .bind(item_id)
        .bind(entry.score)
        .bind(corrected_by_id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

pub(crate) async fn create_submission(
    pool: &PgPool,
    teaching_assignment_id: Uuid,
    submitted_by_id: Uuid,
    weights: &[SubmissionWeight],
    rows: &[SubmittedScoreRow],
) -> Result<Timestamp, AppError> {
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
    .fetch_one(pool)
    .await?;
    Ok(submitted_at.to_jiff())
}
