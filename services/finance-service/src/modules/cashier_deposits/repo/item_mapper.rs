use platform_core::error::AppError;

use super::DepositItemJoinRow;
use crate::modules::cashier_deposits::domain::CashierDepositItemRow;
use crate::shared::enums::CashierDepositSourceType;

pub(super) fn map_item_row(raw: DepositItemJoinRow) -> Result<CashierDepositItemRow, AppError> {
    let source_type: CashierDepositSourceType = raw
        .source_type
        .parse()
        .map_err(|err| AppError::internal(format!("invalid deposit source type: {err}")))?;
    match source_type {
        CashierDepositSourceType::BillPayment => map_bill_payment_item(raw),
        CashierDepositSourceType::SavingsDeposit => map_savings_item(raw),
        CashierDepositSourceType::CashInflow => map_cash_inflow_item(raw),
    }
}

fn map_bill_payment_item(raw: DepositItemJoinRow) -> Result<CashierDepositItemRow, AppError> {
    let source_id = raw
        .payment_id
        .ok_or_else(|| AppError::internal("missing payment_id on BILL_PAYMENT item"))?;
    Ok(CashierDepositItemRow {
        id: raw.id,
        deposit_id: raw.deposit_id,
        source_type: CashierDepositSourceType::BillPayment,
        source_id,
        document_number: raw.payment_receipt_number.unwrap_or_default(),
        transaction_date: raw.payment_date.map_or_else(
            || {
                jiff::tz::TimeZone::UTC
                    .to_datetime(raw.created_at.to_jiff())
                    .date()
            },
            jiff_sqlx::Date::to_jiff,
        ),
        description: "Pembayaran Tagihan".to_owned(),
        counterparty_user_id: raw.payment_payer_user_id,
        counterparty_name: raw.payment_payer_name.unwrap_or_default(),
        counterparty_code: raw.payment_payer_code.unwrap_or_default(),
        source_status: raw.payment_status.unwrap_or_else(|| "UNKNOWN".to_owned()),
        amount: raw.amount,
        is_active: raw.is_active,
        created_at: raw.created_at.to_jiff(),
    })
}

fn map_savings_item(raw: DepositItemJoinRow) -> Result<CashierDepositItemRow, AppError> {
    let source_id = raw
        .savings_transaction_id
        .ok_or_else(|| AppError::internal("missing savings_transaction_id on SAVINGS_DEPOSIT"))?;
    let desc = raw
        .savings_note
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Setoran Tabungan Santri")
        .to_owned();
    Ok(CashierDepositItemRow {
        id: raw.id,
        deposit_id: raw.deposit_id,
        source_type: CashierDepositSourceType::SavingsDeposit,
        source_id,
        document_number: raw.savings_slip_number.unwrap_or_default(),
        transaction_date: raw.savings_date.map_or_else(
            || {
                jiff::tz::TimeZone::UTC
                    .to_datetime(raw.created_at.to_jiff())
                    .date()
            },
            jiff_sqlx::Date::to_jiff,
        ),
        description: desc,
        counterparty_user_id: raw.savings_user_id,
        counterparty_name: String::new(),
        counterparty_code: String::new(),
        source_status: raw.savings_status.unwrap_or_else(|| "UNKNOWN".to_owned()),
        amount: raw.amount,
        is_active: raw.is_active,
        created_at: raw.created_at.to_jiff(),
    })
}

fn map_cash_inflow_item(raw: DepositItemJoinRow) -> Result<CashierDepositItemRow, AppError> {
    let source_id = raw
        .cash_transaction_id
        .ok_or_else(|| AppError::internal("missing cash_transaction_id on CASH_INFLOW"))?;
    let desc = raw
        .cash_tx_description
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .or(raw.cash_tx_category_name)
        .unwrap_or_default();
    Ok(CashierDepositItemRow {
        id: raw.id,
        deposit_id: raw.deposit_id,
        source_type: CashierDepositSourceType::CashInflow,
        source_id,
        document_number: raw.cash_tx_doc_number.unwrap_or_default(),
        transaction_date: raw.cash_tx_date.map_or_else(
            || {
                jiff::tz::TimeZone::UTC
                    .to_datetime(raw.created_at.to_jiff())
                    .date()
            },
            jiff_sqlx::Date::to_jiff,
        ),
        description: desc,
        counterparty_user_id: None,
        counterparty_name: raw.cash_tx_counterparty.unwrap_or_default(),
        counterparty_code: String::new(),
        source_status: raw.cash_tx_status.unwrap_or_else(|| "UNKNOWN".to_owned()),
        amount: raw.amount,
        is_active: raw.is_active,
        created_at: raw.created_at.to_jiff(),
    })
}
