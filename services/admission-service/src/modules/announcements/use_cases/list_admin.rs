use platform_core::error::AppError;
use platform_core::pagination::PaginationParams;

use crate::modules::announcements::dto::{AnnouncementDto, ListAnnouncementsQuery};
use crate::modules::announcements::repo;
use crate::shared::response::{PageMeta, QueueResponse};
use crate::state::AdmissionState;

pub(in crate::modules::announcements) async fn execute(
    state: &AdmissionState,
    query: ListAnnouncementsQuery,
) -> Result<QueueResponse<AnnouncementDto, PageMeta>, AppError> {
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
        query.wave_id,
        query.is_published,
    )
    .await?;

    let items = rows.into_iter().map(AnnouncementDto::from).collect();
    Ok(QueueResponse::new(
        items,
        PageMeta::new(paging.page, paging.limit, total),
    ))
}
