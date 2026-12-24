use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::reports::domain::{
    GeneralLedgerAccount, GeneralLedgerEntry, GeneralLedgerReport, TrialBalanceReport,
    TrialBalanceRow,
};
use crate::shared::enums::{AccountType, JournalSourceType, JournalStatus, NormalBalance};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GeneralLedgerEntryDto {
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GeneralLedgerAccountDto {
    pub account_id: Uuid,
    pub account_code: String,
    pub account_name: String,
    pub account_type: AccountType,
    pub normal_balance: NormalBalance,
    pub opening_balance: i64,
    pub total_debit: i64,
    pub total_credit: i64,
    pub ending_balance: i64,
    pub entries: Vec<GeneralLedgerEntryDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GeneralLedgerReportResponseDto {
    pub date_from: Date,
    pub date_to: Date,
    pub account_id: Option<Uuid>,
    pub fund_id: Option<Uuid>,
    pub accounts: Vec<GeneralLedgerAccountDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TrialBalanceRowDto {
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TrialBalanceReportResponseDto {
    pub date_from: Option<Date>,
    pub as_of_date: Date,
    pub fund_id: Option<Uuid>,
    pub rows: Vec<TrialBalanceRowDto>,
    pub total_opening_debit: i64,
    pub total_opening_credit: i64,
    pub total_period_debit: i64,
    pub total_period_credit: i64,
    pub total_debit: i64,
    pub total_credit: i64,
    pub is_balanced: bool,
}

impl From<GeneralLedgerEntry> for GeneralLedgerEntryDto {
    fn from(entry: GeneralLedgerEntry) -> Self {
        Self {
            journal_entry_id: entry.journal_entry_id,
            entry_number: entry.entry_number,
            entry_date: entry.entry_date,
            source_type: entry.source_type,
            status: entry.status,
            description: entry.description,
            memo: entry.memo,
            fund_id: entry.fund_id,
            fund_code: entry.fund_code,
            fund_name: entry.fund_name,
            debit: entry.debit,
            credit: entry.credit,
            running_balance: entry.running_balance,
        }
    }
}

impl From<GeneralLedgerAccount> for GeneralLedgerAccountDto {
    fn from(account: GeneralLedgerAccount) -> Self {
        Self {
            account_id: account.account_id,
            account_code: account.account_code,
            account_name: account.account_name,
            account_type: account.account_type,
            normal_balance: account.normal_balance,
            opening_balance: account.opening_balance,
            total_debit: account.total_debit,
            total_credit: account.total_credit,
            ending_balance: account.ending_balance,
            entries: account
                .entries
                .into_iter()
                .map(GeneralLedgerEntryDto::from)
                .collect(),
        }
    }
}

impl From<GeneralLedgerReport> for GeneralLedgerReportResponseDto {
    fn from(report: GeneralLedgerReport) -> Self {
        Self {
            date_from: report.date_from,
            date_to: report.date_to,
            account_id: report.account_id,
            fund_id: report.fund_id,
            accounts: report
                .accounts
                .into_iter()
                .map(GeneralLedgerAccountDto::from)
                .collect(),
        }
    }
}

impl From<TrialBalanceRow> for TrialBalanceRowDto {
    fn from(row: TrialBalanceRow) -> Self {
        Self {
            account_id: row.account_id,
            account_code: row.account_code,
            account_name: row.account_name,
            account_type: row.account_type,
            normal_balance: row.normal_balance,
            opening_debit: row.opening_debit,
            opening_credit: row.opening_credit,
            period_debit: row.period_debit,
            period_credit: row.period_credit,
            ending_debit: row.ending_debit,
            ending_credit: row.ending_credit,
        }
    }
}

impl From<TrialBalanceReport> for TrialBalanceReportResponseDto {
    fn from(report: TrialBalanceReport) -> Self {
        Self {
            date_from: report.date_from,
            as_of_date: report.as_of_date,
            fund_id: report.fund_id,
            rows: report
                .rows
                .into_iter()
                .map(TrialBalanceRowDto::from)
                .collect(),
            total_opening_debit: report.total_opening_debit,
            total_opening_credit: report.total_opening_credit,
            total_period_debit: report.total_period_debit,
            total_period_credit: report.total_period_credit,
            total_debit: report.total_debit,
            total_credit: report.total_credit,
            is_balanced: report.is_balanced,
        }
    }
}
