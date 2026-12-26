pub mod account_repo;
mod import_write;
pub mod push_repo;

use std::collections::HashMap;

use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

pub(super) use import_write::{
    RdmImportCreatePlan, RdmImportPlan, RdmImportResult, RdmImportUpdatePlan, apply_import_plan,
};

use super::domain::{RdmSetting, default_rdm_setting};
use super::plan_sheets::RdmPlanItem;
use crate::shared::grading::is_type_weighted;
use crate::shared::types::AssessmentType;

#[derive(sqlx::FromRow)]
struct RdmSettingRow {
    summative_types: Vec<String>,
    sas_type: String,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub(super) struct RdmItemRow {
    pub id: Uuid,
    pub name: String,
    #[sqlx(rename = "type")]
    pub assessment_type_raw: String,
    pub max_score: f64,
    pub material: Option<String>,
    pub kktp: Option<i32>,
}

impl RdmItemRow {
    pub(super) fn assessment_type(&self) -> Result<AssessmentType, AppError> {
        AssessmentType::from_db(&self.assessment_type_raw)
    }

    pub(super) fn into_plan_item(self) -> Result<RdmPlanItem, AppError> {
        let assessment_type = self.assessment_type()?;
        Ok(RdmPlanItem {
            id: self.id,
            name: self.name,
            assessment_type,
            max_score: self.max_score,
            material: self.material,
            kktp: self.kktp,
        })
    }
}

#[derive(sqlx::FromRow)]
struct WeightTypeRow {
    #[sqlx(rename = "type")]
    assessment_type: String,
    weight: f64,
}

#[derive(sqlx::FromRow)]
struct EffectiveScoreRow {
    assessment_item_id: Uuid,
    enrollment_id: Uuid,
    effective_score: Option<f64>,
}

fn parse_setting_row(row: &RdmSettingRow) -> Result<RdmSetting, AppError> {
    let mut summative_types = Vec::with_capacity(row.summative_types.len());
    for raw in &row.summative_types {
        summative_types.push(AssessmentType::from_db(raw)?);
    }
    Ok(RdmSetting {
        summative_types,
        sas_type: AssessmentType::from_db(&row.sas_type)?,
    })
}

pub(super) async fn get_setting(pool: &PgPool) -> Result<RdmSetting, AppError> {
    let row = sqlx::query_as::<_, RdmSettingRow>(
        "SELECT summative_types, sas_type FROM rdm_settings WHERE id = 1",
    )
    .fetch_optional(pool)
    .await?;
    match row {
        Some(found) => parse_setting_row(&found),
        None => Ok(default_rdm_setting()),
    }
}

pub(super) async fn replace_setting(
    pool: &PgPool,
    setting: &RdmSetting,
) -> Result<RdmSetting, AppError> {
    let summative_raw: Vec<&str> = setting
        .summative_types
        .iter()
        .map(|kind| kind.as_str())
        .collect();
    let row = sqlx::query_as::<_, RdmSettingRow>(
        "INSERT INTO rdm_settings (id, summative_types, sas_type, updated_at) \
         VALUES (1, $1, $2, now()) \
         ON CONFLICT (id) DO UPDATE SET \
             summative_types = EXCLUDED.summative_types, \
             sas_type = EXCLUDED.sas_type, \
             updated_at = now() \
         RETURNING summative_types, sas_type",
    )
    .bind(&summative_raw)
    .bind(setting.sas_type.as_str())
    .fetch_one(pool)
    .await?;
    parse_setting_row(&row)
}

pub(super) async fn find_items_by_assignment(
    pool: &PgPool,
    teaching_assignment_id: Uuid,
) -> Result<Vec<RdmItemRow>, AppError> {
    Ok(sqlx::query_as::<_, RdmItemRow>(
        "SELECT id, name, type, max_score, material, kktp \
         FROM assessment_items \
         WHERE teaching_assignment_id = $1 AND deleted_at IS NULL AND is_final_override = FALSE \
         ORDER BY name ASC, id ASC",
    )
    .bind(teaching_assignment_id)
    .fetch_all(pool)
    .await?)
}

pub(super) async fn find_scores_for_items(
    pool: &PgPool,
    item_ids: &[Uuid],
    enrollment_ids: &[Uuid],
) -> Result<HashMap<Uuid, HashMap<Uuid, f64>>, AppError> {
    if item_ids.is_empty() || enrollment_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows = sqlx::query_as::<_, EffectiveScoreRow>(
        "SELECT assessment_item_id, enrollment_id, COALESCE(adjusted_score, score) AS effective_score \
         FROM student_scores \
         WHERE assessment_item_id = ANY($1) \
           AND enrollment_id = ANY($2) \
           AND deleted_at IS NULL",
    )
    .bind(item_ids)
    .bind(enrollment_ids)
    .fetch_all(pool)
    .await?;

    let mut out: HashMap<Uuid, HashMap<Uuid, f64>> = HashMap::new();
    for row in rows {
        if let Some(score) = row.effective_score {
            out.entry(row.assessment_item_id)
                .or_default()
                .insert(row.enrollment_id, score);
        }
    }
    Ok(out)
}

pub(super) async fn type_weighted_summative(
    pool: &PgPool,
    teaching_assignment_id: Uuid,
) -> Result<Option<HashMap<AssessmentType, f64>>, AppError> {
    let rows = sqlx::query_as::<_, WeightTypeRow>(
        "SELECT type, weight FROM assessment_weights WHERE teaching_assignment_id = $1",
    )
    .bind(teaching_assignment_id)
    .fetch_all(pool)
    .await?;
    let mut map = HashMap::with_capacity(rows.len());
    for row in rows {
        map.insert(AssessmentType::from_db(&row.assessment_type)?, row.weight);
    }
    Ok(is_type_weighted(&map).then_some(map))
}
