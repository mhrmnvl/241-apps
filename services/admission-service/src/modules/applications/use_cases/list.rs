use platform_core::error::AppError;

use crate::modules::applications::domain::dto::ListApplicationsQuery;
use crate::modules::applications::domain::dto_summary::ApplicationSummaryDto;
use crate::modules::applications::repo::queries::list_applications;
use crate::shared::response::{PageMeta, QueueResponse};
use crate::state::AdmissionState;

pub(in crate::modules::applications) async fn execute(
    state: &AdmissionState,
    query: ListApplicationsQuery,
) -> Result<QueueResponse<ApplicationSummaryDto, PageMeta>, AppError> {
    let page = query.page.unwrap_or(1).max(1);
    let limit = query.limit.unwrap_or(10).clamp(1, 100);
    let offset = (page - 1).saturating_mul(limit);

    let (items, total) = list_applications(
        &state.pool,
        query.search.as_deref(),
        query.status,
        query.wave_id,
        limit,
        offset,
    )
    .await?;

    Ok(QueueResponse::new(items, PageMeta::new(page, limit, total)))
}
