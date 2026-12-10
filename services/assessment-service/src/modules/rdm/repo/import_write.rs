use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::RDM_DEFAULT_MAX_SCORE;
use crate::shared::types::AssessmentType;

#[derive(Debug, Clone)]
pub(in super::super) struct RdmImportScoreRecord {
    pub enrollment_id: Uuid,
    pub score: f64,
}

#[derive(Debug, Clone)]
pub(in super::super) struct RdmImportCreatePlan {
    pub name: String,
    pub assessment_type: AssessmentType,
    pub material: Option<String>,
    pub kktp: Option<i32>,
    pub scores: Vec<RdmImportScoreRecord>,
}

#[derive(Debug, Clone)]
pub(in super::super) struct RdmImportUpdatePlan {
    pub item_id: Uuid,
    pub material: Option<String>,
    pub kktp: Option<i32>,
    pub scores: Vec<RdmImportScoreRecord>,
}

#[derive(Debug, Clone)]
pub(in super::super) struct RdmImportPlan {
    pub teaching_assignment_id: Uuid,
    pub creates: Vec<RdmImportCreatePlan>,
    pub updates: Vec<RdmImportUpdatePlan>,
}

#[derive(Debug, Clone, Copy, Default)]
pub(in super::super) struct RdmImportResult {
    pub items_created: usize,
    pub items_updated: usize,
    pub scores_written: usize,
}

async fn upsert_scores_tx(
    tx: &mut Transaction<'_, Postgres>,
    item_id: Uuid,
    scores: &[RdmImportScoreRecord],
) -> Result<usize, AppError> {
    for record in scores {
        sqlx::query(
            "INSERT INTO student_scores \
             (enrollment_id, assessment_item_id, score, corrected_by_id, corrected_at, updated_at) \
             VALUES ($1, $2, $3, NULL, NULL, NOW()) \
             ON CONFLICT (enrollment_id, assessment_item_id) DO UPDATE SET \
                 score = EXCLUDED.score, \
                 corrected_by_id = NULL, \
                 corrected_at = NULL, \
                 deleted_at = NULL, \
                 updated_at = NOW()",
        )
        .bind(record.enrollment_id)
        .bind(item_id)
        .bind(record.score)
        .execute(&mut **tx)
        .await?;
    }
    Ok(scores.len())
}

pub(in super::super) async fn apply_import_plan(
    pool: &PgPool,
    plan: &RdmImportPlan,
) -> Result<RdmImportResult, AppError> {
    if plan.creates.is_empty() && plan.updates.is_empty() {
        return Ok(RdmImportResult::default());
    }
    let mut tx = pool.begin().await?;
    let mut result = RdmImportResult::default();

    for create in &plan.creates {
        let item_id: Uuid = sqlx::query_scalar(
            "INSERT INTO assessment_items \
             (teaching_assignment_id, name, type, weight, max_score, material, kktp) \
             VALUES ($1, $2, $3, 1, $4, $5, $6) RETURNING id",
        )
        .bind(plan.teaching_assignment_id)
        .bind(&create.name)
        .bind(create.assessment_type.as_str())
        .bind(RDM_DEFAULT_MAX_SCORE)
        .bind(&create.material)
        .bind(create.kktp)
        .fetch_one(&mut *tx)
        .await?;
        result.items_created += 1;
        result.scores_written += upsert_scores_tx(&mut tx, item_id, &create.scores).await?;
    }

    for update in &plan.updates {
        if update.material.is_some() || update.kktp.is_some() {
            let affected = sqlx::query(
                "UPDATE assessment_items \
                 SET material = COALESCE($2, material), \
                     kktp = COALESCE($3, kktp) \
                 WHERE id = $1 AND deleted_at IS NULL",
            )
            .bind(update.item_id)
            .bind(&update.material)
            .bind(update.kktp)
            .execute(&mut *tx)
            .await?;
            if affected.rows_affected() == 0 {
                return Err(AppError::not_found("Komponen penilaian tidak ditemukan"));
            }
            result.items_updated += 1;
        }
        result.scores_written += upsert_scores_tx(&mut tx, update.item_id, &update.scores).await?;
    }

    tx.commit().await?;
    Ok(result)
}
