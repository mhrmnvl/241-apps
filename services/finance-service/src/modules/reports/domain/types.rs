use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::isak35_types::{ActivityReport, BalanceSheetReport, CashFlowReport};
use super::stage2_types::{ArrearsReport, SavingsRecapReport};
use crate::shared::enums::{
    AccountType, CategoryDirection, CategoryScope, FundKind, FundRestriction, JournalSourceType,
    JournalStatus, NormalBalance,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum ReportType {
    Cashbook,
    FundCashbook,
    GeneralLedger,
    TrialBalance,
    Activity,
    BalanceSheet,
    CashFlow,
    Arrears,
    SavingsRecap,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ExportFormat {
    #[default]
    Xlsx,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CashbookEntry {
    pub journal_entry_id: Uuid,
    pub entry_number: String,
    pub entry_date: Date,
    pub source_type: JournalSourceType,
    pub status: JournalStatus,
    pub description: String,
    pub memo: Option<String>,
    pub cash_account_id: Uuid,
    pub cash_account_code: String,
    pub cash_account_name: String,
    pub fund_id: Option<Uuid>,
    pub fund_code: Option<String>,
    pub fund_name: Option<String>,
    pub category_id: Option<Uuid>,
    pub category_code: Option<String>,
    pub category_name: Option<String>,
    pub category_direction: Option<CategoryDirection>,
    pub category_scope: Option<CategoryScope>,
    pub debit: i64,
    pub credit: i64,
    pub running_balance: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CashbookReport {
    pub from_date: Date,
    pub to_date: Date,
    pub cash_account_id: Option<Uuid>,
    pub fund_id: Option<Uuid>,
    pub opening_balance: i64,
    pub total_debit: i64,
    pub total_credit: i64,
    pub ending_balance: i64,
    pub entries: Vec<CashbookEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FundCashbookHeader {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub restriction: FundRestriction,
    pub kind: FundKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FundCashbookCategoryBreakdown {
    pub category_id: Option<Uuid>,
    pub category_code: Option<String>,
    pub category_name: Option<String>,
    pub direction: Option<CategoryDirection>,
    pub scope: Option<CategoryScope>,
    pub debit: i64,
    pub credit: i64,
    pub net: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FundCashbookReport {
    pub from_date: Date,
    pub to_date: Date,
    pub fund: Option<FundCashbookHeader>,
    pub opening_balance: i64,
    pub total_debit: i64,
    pub total_credit: i64,
    pub ending_balance: i64,
    pub category_breakdown: Vec<FundCashbookCategoryBreakdown>,
    pub entries: Vec<CashbookEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GeneralLedgerEntry {
    pub journal_entry_id: Uuid,
    pub entry_number: String,
    pub entry_date: Date,
    pub source_type: JournalSourceType,
    pub status: JournalStatus,
    pub description: String,
    pub memo: Option<String>,
    pub fund_id: Option<Uuid>,
    pub fund_code: Option<String>,
    pub fund_name: Option<String>,
    pub debit: i64,
    pub credit: i64,
    pub running_balance: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GeneralLedgerAccount {
    pub account_id: Uuid,
    pub account_code: String,
    pub account_name: String,
    pub account_type: AccountType,
    pub normal_balance: NormalBalance,
    pub opening_balance: i64,
    pub total_debit: i64,
    pub total_credit: i64,
    pub ending_balance: i64,
    pub entries: Vec<GeneralLedgerEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GeneralLedgerReport {
    pub from_date: Date,
    pub to_date: Date,
    pub account_id: Option<Uuid>,
    pub fund_id: Option<Uuid>,
    pub accounts: Vec<GeneralLedgerAccount>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TrialBalanceRow {
    pub account_id: Uuid,
    pub account_code: String,
    pub account_name: String,
    pub account_type: AccountType,
    pub normal_balance: NormalBalance,
    pub opening_debit: i64,
    pub opening_credit: i64,
    pub period_debit: i64,
    pub period_credit: i64,
    pub ending_debit: i64,
    pub ending_credit: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TrialBalanceReport {
    pub from_date: Option<Date>,
    pub as_of_date: Date,
    pub fund_id: Option<Uuid>,
    pub rows: Vec<TrialBalanceRow>,
    pub total_opening_debit: i64,
    pub total_opening_credit: i64,
    pub total_period_debit: i64,
    pub total_period_credit: i64,
    pub total_debit: i64,
    pub total_credit: i64,
    pub is_balanced: bool,
}

#[derive(Debug, Clone)]
pub(crate) enum ReportExportPayload {
    Cashbook(CashbookReport),
    FundCashbook(FundCashbookReport),
    GeneralLedger(GeneralLedgerReport),
    TrialBalance(TrialBalanceReport),
    Activity(ActivityReport),
    BalanceSheet(BalanceSheetReport),
    CashFlow(CashFlowReport),
    Arrears(ArrearsReport),
    SavingsRecap(SavingsRecapReport),
}
