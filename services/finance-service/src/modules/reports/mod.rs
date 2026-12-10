pub mod domain;
pub mod dto;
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
#[expect(unused_imports, reason = "consumed by Task 11 report Excel exporter")]
pub(crate) use use_cases::activity::{GetActivityInput, execute as load_activity_report};
#[expect(unused_imports, reason = "consumed by Task 11 report Excel exporter")]
pub(crate) use use_cases::arrears::{GetArrearsInput, execute as load_arrears_report};
#[expect(unused_imports, reason = "consumed by Task 11 report Excel exporter")]
pub(crate) use use_cases::balance_sheet::{
    GetBalanceSheetInput, execute as load_balance_sheet_report,
};
#[expect(unused_imports, reason = "consumed by Task 11 report Excel exporter")]
pub(crate) use use_cases::cash_flow::{GetCashFlowInput, execute as load_cash_flow_report};
#[expect(unused_imports, reason = "consumed by Task 11 report Excel exporter")]
pub(crate) use use_cases::cashbook::{GetCashbookInput, execute as load_cashbook_report};
#[expect(unused_imports, reason = "consumed by Task 11 report Excel exporter")]
pub(crate) use use_cases::fund_cashbook::{
    GetFundCashbookInput, execute as load_fund_cashbook_report,
};
#[expect(unused_imports, reason = "consumed by Task 11 report Excel exporter")]
pub(crate) use use_cases::general_ledger::{
    GetGeneralLedgerInput, execute as load_general_ledger_report,
};
#[expect(unused_imports, reason = "consumed by Task 11 report Excel exporter")]
pub(crate) use use_cases::savings_card::{
    GetSavingsCardInput, execute as load_savings_card_report,
};
#[expect(unused_imports, reason = "consumed by Task 11 report Excel exporter")]
pub(crate) use use_cases::savings_recap::{
    GetSavingsRecapInput, execute as load_savings_recap_report,
};
#[expect(unused_imports, reason = "consumed by Task 11 report Excel exporter")]
pub(crate) use use_cases::student_bills::{
    GetStudentBillsInput, execute as load_student_bills_report,
};
#[expect(unused_imports, reason = "consumed by Task 11 report Excel exporter")]
pub(crate) use use_cases::trial_balance::{
    GetTrialBalanceInput, execute as load_trial_balance_report,
};

use crate::state::FinanceState;

pub(crate) fn router() -> Router<FinanceState> {
    http::router()
}
