mod bill_payments;
mod cash_inflows;
mod savings;

use platform_core::error::AppError;
use sqlx::PgPool;

use super::ListUnremittedFilter;
use crate::modules::cashier_deposits::domain::UnremittedCashReceiptRow;
use crate::shared::enums::CashierDepositSourceType;

pub(in crate::modules::cashier_deposits) async fn find_unremitted(
    pool: &PgPool,
    filter: &ListUnremittedFilter,
) -> Result<Vec<UnremittedCashReceiptRow>, AppError> {
    let mut rows = Vec::new();
    if filter
        .source_type
        .is_none_or(|t| t == CashierDepositSourceType::BillPayment)
    {
        rows.extend(bill_payments::query(pool, filter).await?);
    }
    if filter
        .source_type
        .is_none_or(|t| t == CashierDepositSourceType::SavingsDeposit)
    {
        rows.extend(savings::query(pool, filter).await?);
    }
    if filter
        .source_type
        .is_none_or(|t| t == CashierDepositSourceType::CashInflow)
    {
        rows.extend(cash_inflows::query(pool, filter).await?);
    }

    rows.sort_by(|a, b| {
        b.transaction_date
            .cmp(&a.transaction_date)
            .then_with(|| b.created_at.cmp(&a.created_at))
            .then_with(|| b.source_id.cmp(&a.source_id))
    });
    Ok(rows)
}
