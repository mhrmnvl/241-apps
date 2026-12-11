use std::collections::HashMap;

use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::waves::{
    MOVABLE_STATUSES, TargetWaveCandidate, count_filled_by_wave, pick_target_wave,
};

#[derive(Debug, Clone)]
pub(in crate::modules::payments) struct TargetWaveSummary {
    pub name: String,
    pub registration_fee: i64,
}

#[derive(Debug, FromRow)]
struct CandidateWaveRow {
    id: Uuid,
    name: String,
    academic_year_id: Uuid,
    start_date: jiff_sqlx::Date,
    quota: i32,
    registration_fee: i64,
}

async fn select_target_wave(
    tx: &mut Transaction<'_, Postgres>,
    source_wave_id: Uuid,
    academic_year_id: Uuid,
    source_start_date: Date,
    today: Date,
) -> Result<Option<(Uuid, TargetWaveSummary)>, AppError> {
    let rows: Vec<CandidateWaveRow> = sqlx::query_as(
        "SELECT id, name, academic_year_id, start_date, quota, registration_fee \
         FROM admission_waves \
         WHERE academic_year_id = $1 AND is_active = true AND deleted_at IS NULL \
           AND end_date >= $2 AND id <> $3 \
         ORDER BY start_date ASC, id ASC",
    )
    .bind(academic_year_id)
    .bind(jiff_sqlx::Date::from(today))
    .bind(source_wave_id)
    .fetch_all(&mut **tx)
    .await?;
    let cand_ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let filled_map = count_filled_by_wave(&mut **tx, &cand_ids).await?;
    let candidates: Vec<TargetWaveCandidate> = rows
        .iter()
        .map(|r| TargetWaveCandidate {
            id: r.id,
            academic_year_id: r.academic_year_id,
            start_date: r.start_date.to_jiff(),
            quota: r.quota,
            filled_count: filled_map.get(&r.id).copied().unwrap_or(0),
        })
        .collect();
    let meta_by_id: HashMap<Uuid, TargetWaveSummary> = rows
        .into_iter()
        .map(|r| {
            (
                r.id,
                TargetWaveSummary {
                    name: r.name,
                    registration_fee: r.registration_fee,
                },
            )
        })
        .collect();
    let Some(picked) = pick_target_wave(
        source_wave_id,
        academic_year_id,
        source_start_date,
        &candidates,
    ) else {
        return Ok(None);
    };
    Ok(meta_by_id.get(&picked.id).cloned().map(|s| (picked.id, s)))
}

async fn move_unverified_applications(
    tx: &mut Transaction<'_, Postgres>,
    source_wave_id: Uuid,
    target_wave_id: Uuid,
    registration_fee: i64,
) -> Result<Vec<Uuid>, AppError> {
    let movable_statuses: Vec<&str> = MOVABLE_STATUSES.iter().map(|s| s.as_str()).collect();
    let moved_ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT a.id \
         FROM admission_applications a \
         JOIN admission_payments p ON p.application_id = a.id \
         WHERE a.wave_id = $1 AND a.deleted_at IS NULL \
           AND a.status = ANY($2) AND p.status <> 'VERIFIED' \
         ORDER BY a.id ASC",
    )
    .bind(source_wave_id)
    .bind(&movable_statuses)
    .fetch_all(&mut **tx)
    .await?;

    if !moved_ids.is_empty() {
        sqlx::query(
            "UPDATE admission_applications SET wave_id = $1, updated_at = NOW() WHERE id = ANY($2)",
        )
        .bind(target_wave_id)
        .bind(&moved_ids)
        .execute(&mut **tx)
        .await?;
        sqlx::query(
            "UPDATE admission_payments SET amount = $1, updated_at = NOW() WHERE application_id = ANY($2)",
        )
        .bind(registration_fee)
        .bind(&moved_ids)
        .execute(&mut **tx)
        .await?;
    }
    Ok(moved_ids)
}

pub(super) async fn rollover_unverified(
    tx: &mut Transaction<'_, Postgres>,
    source_wave_id: Uuid,
    academic_year_id: Uuid,
    source_start_date: Date,
    today: Date,
) -> Result<(Vec<Uuid>, Option<TargetWaveSummary>), AppError> {
    let Some((target_id, summary)) = select_target_wave(
        tx,
        source_wave_id,
        academic_year_id,
        source_start_date,
        today,
    )
    .await?
    else {
        return Ok((Vec::new(), None));
    };

    let moved_ids =
        move_unverified_applications(tx, source_wave_id, target_id, summary.registration_fee)
            .await?;
    Ok((moved_ids, Some(summary)))
}
