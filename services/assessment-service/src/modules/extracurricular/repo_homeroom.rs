use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use serde_json::Value;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::domain::{NormalizedScoreRow, merge_homeroom_extracurriculars};

#[derive(sqlx::FromRow)]
struct HomeroomExtraRow {
    enrollment_id: Uuid,
    extracurriculars: Value,
}

fn collect_unique_enrollment_ids(rows: &[&NormalizedScoreRow]) -> Vec<Uuid> {
    let mut seen = HashSet::with_capacity(rows.len());
    let mut unique = Vec::with_capacity(rows.len());
    for row in rows {
        if seen.insert(row.enrollment_id) {
            unique.push(row.enrollment_id);
        }
    }
    unique
}

async fn upsert_homeroom_extras_tx(
    tx: &mut Transaction<'_, Postgres>,
    enrollment_id: Uuid,
    next: Value,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO homeroom_records (enrollment_id, extracurriculars, updated_at) \
         VALUES ($1, $2, NOW()) \
         ON CONFLICT (enrollment_id) DO UPDATE SET \
             extracurriculars = EXCLUDED.extracurriculars, \
             updated_at = NOW()",
    )
    .bind(enrollment_id)
    .bind(next)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(super) async fn sync_homeroom_records_tx(
    tx: &mut Transaction<'_, Postgres>,
    roster_name: &str,
    rows: &[&NormalizedScoreRow],
) -> Result<(), AppError> {
    let unique_ids = collect_unique_enrollment_ids(rows);
    let existing: Vec<HomeroomExtraRow> = sqlx::query_as(
        "SELECT enrollment_id, extracurriculars \
         FROM homeroom_records \
         WHERE enrollment_id = ANY($1) \
         FOR UPDATE",
    )
    .bind(&unique_ids)
    .fetch_all(&mut **tx)
    .await?;
    let existing_ids: HashSet<Uuid> = existing.iter().map(|r| r.enrollment_id).collect();
    let mut current_map: HashMap<Uuid, Value> = existing
        .into_iter()
        .map(|r| (r.enrollment_id, r.extracurriculars))
        .collect();
    let mut dirty = HashSet::with_capacity(unique_ids.len());
    for row in rows {
        let base = current_map
            .get(&row.enrollment_id)
            .cloned()
            .unwrap_or_else(|| Value::Array(Vec::new()));
        let merged = merge_homeroom_extracurriculars(
            &base,
            roster_name,
            row.grade,
            row.description.as_deref(),
        );
        if existing_ids.contains(&row.enrollment_id)
            || row.grade.is_some()
            || row.description.is_some()
        {
            dirty.insert(row.enrollment_id);
        }
        current_map.insert(row.enrollment_id, merged);
    }
    for enrollment_id in unique_ids {
        if let Some(next) = dirty
            .contains(&enrollment_id)
            .then(|| current_map.remove(&enrollment_id))
            .flatten()
        {
            upsert_homeroom_extras_tx(tx, enrollment_id, next).await?;
        }
    }
    Ok(())
}
