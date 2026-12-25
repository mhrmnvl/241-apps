use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::payments::domain::PayerPaymentSummary;

#[derive(FromRow)]
struct PayerSummaryDbRow {
    total_posted: i64,
    posted_count: i64,
    voided_count: i64,
}

pub async fn get_payer_payment_summary(
    pool: &PgPool,
    payer_user_id: Uuid,
) -> Result<PayerPaymentSummary, AppError> {
    let row: PayerSummaryDbRow = sqlx::query_as(
        "SELECT \
            COALESCE(SUM(CASE WHEN status = 'POSTED' THEN total_amount ELSE 0 END), 0)::BIGINT \
                AS total_posted, \
            COUNT(*) FILTER (WHERE status = 'POSTED')::BIGINT AS posted_count, \
            COUNT(*) FILTER (WHERE status = 'VOIDED')::BIGINT AS voided_count \
         FROM student_payments \
         WHERE payer_user_id = $1",
    )
    .bind(payer_user_id)
    .fetch_one(pool)
    .await?;
    Ok(PayerPaymentSummary {
        total_posted_amount: row.total_posted,
        posted_count: row.posted_count,
        voided_count: row.voided_count,
    })
}
