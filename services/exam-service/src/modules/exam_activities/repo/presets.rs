use std::collections::HashMap;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_activities::domain::PolicyPresetRecord;
use crate::shared::policy::{ExamType, default_policy, parse_policy};

const ORDERED_TYPES: [ExamType; 4] = [
    ExamType::Daily,
    ExamType::Assignment,
    ExamType::Midterm,
    ExamType::Final,
];

#[derive(FromRow)]
struct PresetRow {
    id: Uuid,
    name: String,
    policy: Value,
    updated_at: DateTime<Utc>,
}

pub(crate) async fn find_preset(
    pool: &PgPool,
    exam_type: ExamType,
) -> Result<Option<(Uuid, Value)>, ExamError> {
    let row: Option<(Uuid, Value)> =
        sqlx::query_as("SELECT id, policy FROM exam_policy_presets WHERE name = $1")
            .bind(exam_type.as_str())
            .fetch_optional(pool)
            .await?;
    Ok(row)
}

pub(crate) async fn list_presets(pool: &PgPool) -> Result<Vec<PolicyPresetRecord>, ExamError> {
    let names: Vec<&str> = ORDERED_TYPES.iter().map(|t| t.as_str()).collect();
    let rows: Vec<PresetRow> = sqlx::query_as(
        "SELECT id, name, policy, updated_at FROM exam_policy_presets WHERE name = ANY($1)",
    )
    .bind(&names)
    .fetch_all(pool)
    .await?;
    let mut by_type = HashMap::with_capacity(rows.len());
    for row in rows {
        let exam_type = ExamType::from_str(&row.name)?;
        by_type.insert(exam_type, row);
    }
    let mut out = Vec::with_capacity(ORDERED_TYPES.len());
    for exam_type in ORDERED_TYPES {
        if let Some(row) = by_type.remove(&exam_type) {
            out.push(PolicyPresetRecord {
                id: row.id,
                exam_type,
                policy: parse_policy(&row.policy, default_policy(exam_type))?,
                updated_at: row.updated_at,
            });
        }
    }
    Ok(out)
}

pub(crate) async fn update_preset(
    pool: &PgPool,
    exam_type: ExamType,
    patch: &Value,
) -> Result<Option<PolicyPresetRecord>, ExamError> {
    let mut tx = pool.begin().await?;
    let Some(locked) = sqlx::query_as::<_, PresetRow>(
        "SELECT id, name, policy, updated_at FROM exam_policy_presets WHERE name = $1 FOR UPDATE",
    )
    .bind(exam_type.as_str())
    .fetch_optional(&mut *tx)
    .await?
    else {
        return Ok(None);
    };
    let before = parse_policy(&locked.policy, default_policy(exam_type))?;
    let merged = parse_policy(patch, before)?;
    let policy_json =
        serde_json::to_value(merged).map_err(|e| ExamError::internal(e.to_string()))?;
    let updated: PresetRow = sqlx::query_as(
        "UPDATE exam_policy_presets SET policy = $2, updated_at = NOW()
         WHERE name = $1
         RETURNING id, name, policy, updated_at",
    )
    .bind(exam_type.as_str())
    .bind(&policy_json)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Some(PolicyPresetRecord {
        id: updated.id,
        exam_type,
        policy: merged,
        updated_at: updated.updated_at,
    }))
}
