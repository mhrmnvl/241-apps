use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::RDM_DEFAULT_MAX_SCORE;
use crate::modules::assessment::score_writer::{ScoreRow, ScoreSource, write_scores_tx};
use crate::shared::classroom_lock::{ClassScope, ensure_class_unlocked_tx};
use crate::shared::types::AssessmentType;

#[derive(Debug, Clone)]
pub(in super::super) struct RdmImportCreatePlan {
    pub name: String,
    pub assessment_type: AssessmentType,
    pub material: Option<String>,
    pub kktp: Option<i32>,
    pub scores: Vec<ScoreRow>,
}

#[derive(Debug, Clone)]
pub(in super::super) struct RdmImportUpdatePlan {
    pub item_id: Uuid,
    pub sheet_name: String,
    pub material: Option<String>,
    pub kktp: Option<i32>,
    pub scores: Vec<ScoreRow>,
    pub score_rows: Vec<u32>,
}

#[derive(Debug, Clone)]
pub(in super::super) struct RdmImportPlan {
    pub teaching_assignment_id: Uuid,
    pub class: ClassScope,
    pub creates: Vec<RdmImportCreatePlan>,
    pub updates: Vec<RdmImportUpdatePlan>,
}

#[derive(Debug, Clone, Copy, Default)]
pub(in super::super) struct RdmImportResult {
    pub items_created: usize,
    pub items_updated: usize,
    pub scores_written: usize,
}

async fn create_item_tx(
    tx: &mut Transaction<'_, Postgres>,
    teaching_assignment_id: Uuid,
    create: &RdmImportCreatePlan,
) -> Result<Uuid, AppError> {
    Ok(sqlx::query_scalar(
        "INSERT INTO assessment_items \
         (teaching_assignment_id, name, type, weight, max_score, material, kktp) \
         VALUES ($1, $2, $3, 1, $4, $5, $6) RETURNING id",
    )
    .bind(teaching_assignment_id)
    .bind(&create.name)
    .bind(create.assessment_type.as_str())
    .bind(RDM_DEFAULT_MAX_SCORE)
    .bind(&create.material)
    .bind(create.kktp)
    .fetch_one(&mut **tx)
    .await?)
}

async fn update_item_tx(
    tx: &mut Transaction<'_, Postgres>,
    update: &RdmImportUpdatePlan,
) -> Result<usize, AppError> {
    if update.material.is_none() && update.kktp.is_none() {
        return Ok(0);
    }
    let affected = sqlx::query(
        "UPDATE assessment_items \
         SET material = COALESCE($2, material), \
             kktp = COALESCE($3, kktp) \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(update.item_id)
    .bind(&update.material)
    .bind(update.kktp)
    .execute(&mut **tx)
    .await?;
    if affected.rows_affected() == 0 {
        return Err(AppError::not_found("ASSESSMENT_NOT_FOUND"));
    }
    Ok(1)
}

pub(in super::super) async fn apply_import_plan(
    pool: &PgPool,
    plan: &RdmImportPlan,
) -> Result<RdmImportResult, AppError> {
    if plan.creates.is_empty() && plan.updates.is_empty() {
        return Ok(RdmImportResult::default());
    }
    let mut tx = pool.begin().await?;
    ensure_class_unlocked_tx(&mut tx, &plan.class).await?;
    let source = ScoreSource::RdmImport;
    let mut result = RdmImportResult::default();
    for create in &plan.creates {
        let item_id = create_item_tx(&mut tx, plan.teaching_assignment_id, create).await?;
        result.items_created += 1;
        result.scores_written +=
            write_scores_tx(&mut tx, &plan.class, item_id, source, None, &create.scores).await?;
    }
    for update in &plan.updates {
        let item_id = update.item_id;
        result.items_updated += update_item_tx(&mut tx, update).await?;
        result.scores_written +=
            write_scores_tx(&mut tx, &plan.class, item_id, source, None, &update.scores).await?;
    }
    tx.commit().await?;
    Ok(result)
}
