use std::collections::HashMap;

use platform_core::error::AppError;
use platform_core::pagination::{NormalizedPagination, PaginationParams};
use uuid::Uuid;

use crate::modules::enrollments::domain::dto::{
    EnrollmentMetaDto, EnrollmentQueueQuery, EnrollmentRowDto, EnrollmentTab, EnrollmentYearDto,
};
use crate::modules::enrollments::repo;
use crate::shared::response::{QueueResponse, compute_total_pages};
use crate::state::AdmissionState;

pub(in crate::modules::enrollments) async fn get_queue(
    state: &AdmissionState,
    query: EnrollmentQueueQuery,
) -> Result<QueueResponse<EnrollmentRowDto, EnrollmentMetaDto>, AppError> {
    let paging = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let NormalizedPagination { page, limit, .. } = paging;
    let tab = query.tab.unwrap_or(EnrollmentTab::Ready);
    let (records, total, counts, year_locks) = repo::find_queue(
        &state.pool,
        tab,
        query.search.as_deref(),
        query.wave_id,
        paging,
    )
    .await?;
    let year_ids: Vec<Uuid> = year_locks.iter().map(|y| y.academic_year_id).collect();
    let names = state
        .reference_lookup
        .list_academic_years(&year_ids)
        .await?;
    let name_map: HashMap<Uuid, String> = names.into_iter().map(|n| (n.id, n.name)).collect();
    let years = year_locks
        .into_iter()
        .map(|y| EnrollmentYearDto {
            academic_year_id: y.academic_year_id,
            academic_year_name: name_map.get(&y.academic_year_id).cloned(),
            locked: y.locked_at.is_some(),
            locked_at: y.locked_at,
        })
        .collect();
    Ok(QueueResponse::new(
        records,
        EnrollmentMetaDto {
            page,
            limit,
            total,
            total_pages: compute_total_pages(total, limit),
            counts,
            years,
        },
    ))
}
