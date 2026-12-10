pub mod domain;
pub mod dto;
mod excel;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

pub use domain::{
    ActivityLineRow, ActivityReport, ArrearsPayerItem, ArrearsReport, ArrearsReportTotals,
    BalanceSheetAccountRow, BalanceSheetReport, BalanceSheetTotals, CashFlowItem, CashFlowReport,
    CashbookEntry, CashbookReport, ExportFormat, FundCashbookCategoryBreakdown, FundCashbookHeader,
    FundCashbookReport, GeneralLedgerAccount, GeneralLedgerEntry, GeneralLedgerReport,
    PayerDirectoryEntry, ReportExportPayload, ReportType, SavingsCardReport, SavingsRecapItem,
    SavingsRecapReport, SavingsRecapTotals, StudentBillsPaymentsSummary, StudentBillsReport,
    StudentBillsReportSummary, StudentLedgerBillItem, TriColumnAmount, TrialBalanceReport,
    TrialBalanceRow,
};

use crate::state::FinanceState;

pub(crate) fn router() -> Router<FinanceState> {
    http::router()
}

pub(crate) fn bulk_router() -> Router<FinanceState> {
    http::bulk_router()
}
