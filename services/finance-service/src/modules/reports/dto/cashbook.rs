use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::reports::domain::{
    CashbookEntry, CashbookReport, FundCashbookCategoryBreakdown, FundCashbookHeader,
    FundCashbookReport,
};
use crate::shared::enums::{
    CategoryDirection, CategoryScope, FundKind, FundRestriction, JournalSourceType, JournalStatus,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CashbookEntryDto {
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CashbookReportResponseDto {
    pub from_date: Date,
    pub to_date: Date,
    pub cash_account_id: Option<Uuid>,
    pub fund_id: Option<Uuid>,
    pub opening_balance: i64,
    pub total_debit: i64,
    pub total_credit: i64,
    pub ending_balance: i64,
    pub entries: Vec<CashbookEntryDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FundCashbookHeaderDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub restriction: FundRestriction,
    pub kind: FundKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FundCashbookCategoryBreakdownDto {
    pub category_id: Option<Uuid>,
    pub category_code: Option<String>,
    pub category_name: Option<String>,
    pub direction: Option<CategoryDirection>,
    pub scope: Option<CategoryScope>,
    pub debit: i64,
    pub credit: i64,
    pub net: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FundCashbookReportResponseDto {
    pub from_date: Date,
    pub to_date: Date,
    pub fund: Option<FundCashbookHeaderDto>,
    pub opening_balance: i64,
    pub total_debit: i64,
    pub total_credit: i64,
    pub ending_balance: i64,
    pub category_breakdown: Vec<FundCashbookCategoryBreakdownDto>,
    pub entries: Vec<CashbookEntryDto>,
}

impl From<CashbookEntry> for CashbookEntryDto {
    fn from(entry: CashbookEntry) -> Self {
        Self {
            journal_entry_id: entry.journal_entry_id,
            entry_number: entry.entry_number,
            entry_date: entry.entry_date,
            source_type: entry.source_type,
            status: entry.status,
            description: entry.description,
            memo: entry.memo,
            cash_account_id: entry.cash_account_id,
            cash_account_code: entry.cash_account_code,
            cash_account_name: entry.cash_account_name,
            fund_id: entry.fund_id,
            fund_code: entry.fund_code,
            fund_name: entry.fund_name,
            category_id: entry.category_id,
            category_code: entry.category_code,
            category_name: entry.category_name,
            category_direction: entry.category_direction,
            category_scope: entry.category_scope,
            debit: entry.debit,
            credit: entry.credit,
            running_balance: entry.running_balance,
        }
    }
}

impl From<CashbookReport> for CashbookReportResponseDto {
    fn from(report: CashbookReport) -> Self {
        Self {
            from_date: report.from_date,
            to_date: report.to_date,
            cash_account_id: report.cash_account_id,
            fund_id: report.fund_id,
            opening_balance: report.opening_balance,
            total_debit: report.total_debit,
            total_credit: report.total_credit,
            ending_balance: report.ending_balance,
            entries: report
                .entries
                .into_iter()
                .map(CashbookEntryDto::from)
                .collect(),
        }
    }
}

impl From<FundCashbookHeader> for FundCashbookHeaderDto {
    fn from(fund: FundCashbookHeader) -> Self {
        Self {
            id: fund.id,
            code: fund.code,
            name: fund.name,
            restriction: fund.restriction,
            kind: fund.kind,
        }
    }
}

impl From<FundCashbookCategoryBreakdown> for FundCashbookCategoryBreakdownDto {
    fn from(item: FundCashbookCategoryBreakdown) -> Self {
        Self {
            category_id: item.category_id,
            category_code: item.category_code,
            category_name: item.category_name,
            direction: item.direction,
            scope: item.scope,
            debit: item.debit,
            credit: item.credit,
            net: item.net,
        }
    }
}

impl From<FundCashbookReport> for FundCashbookReportResponseDto {
    fn from(report: FundCashbookReport) -> Self {
        Self {
            from_date: report.from_date,
            to_date: report.to_date,
            fund: report.fund.map(FundCashbookHeaderDto::from),
            opening_balance: report.opening_balance,
            total_debit: report.total_debit,
            total_credit: report.total_credit,
            ending_balance: report.ending_balance,
            category_breakdown: report
                .category_breakdown
                .into_iter()
                .map(FundCashbookCategoryBreakdownDto::from)
                .collect(),
            entries: report
                .entries
                .into_iter()
                .map(CashbookEntryDto::from)
                .collect(),
        }
    }
}
