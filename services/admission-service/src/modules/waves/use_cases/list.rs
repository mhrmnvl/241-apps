use std::collections::HashMap;

use platform_core::error::AppError;
use platform_core::pagination::PaginationParams;
use uuid::Uuid;

use super::academic_year_map;
use crate::modules::waves::domain::WaveRow;
use crate::modules::waves::dto::{
    AcademicYearRefDto, ListWavesQuery, WaveCountDto, WaveSummaryDto,
};
use crate::modules::waves::repo;
use crate::shared::response::{PageMeta, QueueResponse};
use crate::shared::time::date_to_utc_midnight;
use crate::state::AdmissionState;

fn to_summary_dto(
    wave: WaveRow,
    applications: i64,
    filled_count: i64,
    academic_year: Option<AcademicYearRefDto>,
) -> WaveSummaryDto {
    WaveSummaryDto {
        academic_year,
        count: WaveCountDto { applications },
        id: wave.id,
        academic_year_id: wave.academic_year_id,
        code: wave.code,
        name: wave.name,
        start_date: date_to_utc_midnight(wave.start_date),
        end_date: date_to_utc_midnight(wave.end_date),
        quota: wave.quota,
        filled_count,
        registration_fee: wave.registration_fee,
        description: wave.description,
        is_active: wave.is_active,
        last_registration_seq: wave.last_registration_seq,
        created_at: wave.created_at,
        updated_at: wave.updated_at,
    }
}

pub(in crate::modules::waves) async fn execute(
    state: &AdmissionState,
    query: ListWavesQuery,
) -> Result<QueueResponse<WaveSummaryDto, PageMeta>, AppError> {
    let paging = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;

    let (rows, total) = repo::reader::find_all_paginated(
        &state.pool,
        paging.offset,
        paging.limit,
        query.search.as_deref(),
        query.academic_year_id,
        query.is_active,
    )
    .await?;

    let wave_ids: Vec<Uuid> = rows.iter().map(|(w, _)| w.id).collect();
    let ay_ids: Vec<Uuid> = rows.iter().map(|(w, _)| w.academic_year_id).collect();
    let (filled_map, ay_map): (HashMap<Uuid, i64>, HashMap<Uuid, AcademicYearRefDto>) = tokio::try_join!(
        repo::count_filled_by_wave(&state.pool, &wave_ids),
        academic_year_map(state, &ay_ids)
    )?;

    let items = rows
        .into_iter()
        .map(|(wave, applications)| {
            let filled = filled_map.get(&wave.id).copied().unwrap_or(0);
            let ay = ay_map.get(&wave.academic_year_id).cloned();
            to_summary_dto(wave, applications, filled, ay)
        })
        .collect();

    Ok(QueueResponse::new(
        items,
        PageMeta::new(paging.page, paging.limit, total),
    ))
}
