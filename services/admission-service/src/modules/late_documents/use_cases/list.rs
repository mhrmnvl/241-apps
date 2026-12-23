use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::pagination::{NormalizedPagination, PaginationParams};
use uuid::Uuid;

use super::list_rows::{build_row, compute_counts, filter_and_sort_rows, missing_dates};
use crate::modules::late_documents::domain::dto::{
    LateDocumentCountsDto, LateDocumentMetaDto, LateDocumentQuery, LateDocumentRowDto,
    LateDocumentYearDto,
};
use crate::modules::late_documents::domain::policy::overdue_after_of;
use crate::modules::late_documents::repo::{self, LateDocumentPair};
use crate::platform::reference_lookup::AcademicTimeline;
use crate::shared::response::{QueueResponse, compute_total_pages};
use crate::state::AdmissionState;

async fn resolve_year_name(
    state: &AdmissionState,
    year_id: Uuid,
    timeline: Option<&AcademicTimeline>,
) -> Result<Option<String>, AppError> {
    if let Some(name) = timeline.and_then(|t| t.year_name.clone()) {
        return Ok(Some(name));
    }
    let years = state
        .reference_lookup
        .list_academic_years(&[year_id])
        .await?;
    Ok(years.into_iter().next().map(|y| y.name))
}

fn empty_queue(page: i64, limit: i64) -> QueueResponse<LateDocumentRowDto, LateDocumentMetaDto> {
    QueueResponse::new(
        Vec::new(),
        LateDocumentMetaDto {
            page,
            limit,
            total: 0,
            total_pages: 0,
            year: None,
            dates_missing: Vec::new(),
            counts: LateDocumentCountsDto {
                on_time: 0,
                late: 0,
                overdue: 0,
                complete: 0,
            },
        },
    )
}

pub(in crate::modules::late_documents) async fn list_late_documents(
    state: &AdmissionState,
    query: LateDocumentQuery,
) -> Result<QueueResponse<LateDocumentRowDto, LateDocumentMetaDto>, AppError> {
    let NormalizedPagination { page, limit, .. } = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let Some(year_id) = repo::resolve_ppdb_year_id(&state.pool).await? else {
        return Ok(empty_queue(page, limit));
    };
    let (pairs, timeline) = tokio::try_join!(
        repo::find_tracked_pairs(&state.pool, year_id),
        state.reference_lookup.first_semester_of(year_id),
    )?;
    let year_name = resolve_year_name(state, year_id, timeline.as_ref()).await?;
    let start_date = timeline.as_ref().and_then(|t| t.start_date);
    let end_date = timeline.as_ref().and_then(|t| t.end_date);
    let overdue_after = overdue_after_of(end_date);
    let now = Timestamp::now();

    let all: Vec<(&LateDocumentPair, LateDocumentRowDto)> = pairs
        .iter()
        .map(|p| (p, build_row(p, start_date, overdue_after, now)))
        .collect();
    let counts = compute_counts(&all);
    let matched = filter_and_sort_rows(all, &query);
    let total = i64::try_from(matched.len()).unwrap_or(i64::MAX);
    let skip = usize::try_from((page - 1).saturating_mul(limit)).unwrap_or(0);
    let take = usize::try_from(limit).unwrap_or(0);
    let page_rows = matched.into_iter().skip(skip).take(take).collect();
    Ok(QueueResponse::new(
        page_rows,
        LateDocumentMetaDto {
            page,
            limit,
            total,
            total_pages: compute_total_pages(total, limit),
            year: Some(LateDocumentYearDto {
                id: year_id,
                name: year_name,
            }),
            dates_missing: missing_dates(start_date, end_date),
            counts,
        },
    ))
}
