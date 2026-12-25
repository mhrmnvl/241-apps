pub mod domain;
pub mod dto;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

pub use domain::{
    BillAdjustmentRow, BillItemPaidUpdate, BillItemRow, BillPaidUpdate, BillRow,
    PayerReceivablesSummary, ReceivablesSummary, bill_schedule_status, compute_bill_item_remaining,
    compute_bill_remaining, compute_bill_status,
};
pub use repo::{
    apply_paid_amounts_tx, find_bills_by_ids, get_payer_receivables_summary,
    get_receivables_summary, list_bills_for_payer, lock_bills_for_update_tx,
};
pub(crate) use use_cases::list::execute as list_bills;

use crate::state::FinanceState;

pub(crate) fn router() -> Router<FinanceState> {
    http::router()
}

pub(crate) fn bulk_router() -> Router<FinanceState> {
    http::bulk_router()
}
