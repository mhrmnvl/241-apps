use platform_core::error::AppError;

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
    let page = query.page.unwrap_or(1).max(1);
    let limit = query.limit.unwrap_or(20).clamp(1, 100);
    let offset = (page - 1).saturating_mul(limit);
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
