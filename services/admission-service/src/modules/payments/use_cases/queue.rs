use platform_core::error::AppError;
use platform_core::pagination::{NormalizedPagination, PaginationParams};

use crate::modules::payments::domain::dto::{
    PaymentQueueMetaDto, PaymentQueueQuery, PaymentQueueRowDto, PaymentQueueStatus,
};
use crate::modules::payments::repo::queue::find_payment_queue;
use crate::shared::response::{QueueResponse, compute_total_pages};
use crate::state::AdmissionState;

pub(in crate::modules::payments) async fn execute(
    state: &AdmissionState,
    query: PaymentQueueQuery,
) -> Result<QueueResponse<PaymentQueueRowDto, PaymentQueueMetaDto>, AppError> {
    let NormalizedPagination {
        page,
        limit,
        offset,
    } = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let status = query.status.unwrap_or(PaymentQueueStatus::Pending);

    let (rows, total, counts) = find_payment_queue(
        &state.pool,
        status,
        query.search.as_deref(),
        query.wave_id,
        limit,
        offset,
    )
    .await?;

    Ok(QueueResponse::new(
        rows,
        PaymentQueueMetaDto {
            page,
            limit,
            total,
            total_pages: compute_total_pages(total, limit),
            counts,
        },
    ))
}
