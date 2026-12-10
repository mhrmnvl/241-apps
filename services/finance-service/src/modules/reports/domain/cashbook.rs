use std::collections::HashMap;

use chrono::NaiveDate;
use uuid::Uuid;

use super::types::{
    CashbookEntry, CashbookReport, FundCashbookCategoryBreakdown, FundCashbookHeader,
    FundCashbookReport,
};
use crate::shared::enums::{CategoryDirection, CategoryScope, JournalSourceType, JournalStatus};

const UNCATEGORIZED_LABEL: &str = "Mutasi Tanpa Kategori (Transfer / Saldo Awal)";

#[derive(Debug, Clone)]
pub struct RawCashbookLine {
    pub journal_entry_id: Uuid,
    pub entry_number: String,
    pub entry_date: NaiveDate,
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
}

fn apply_cash_running_balances(
    opening_balance: i64,
    lines: Vec<RawCashbookLine>,
) -> Vec<CashbookEntry> {
    let mut running = opening_balance;
    lines
        .into_iter()
        .map(|line| {
            running = running
                .saturating_add(line.debit)
                .saturating_sub(line.credit);
            CashbookEntry {
                journal_entry_id: line.journal_entry_id,
                entry_number: line.entry_number,
                entry_date: line.entry_date,
                source_type: line.source_type,
                status: line.status,
                description: line.description,
                memo: line.memo,
                cash_account_id: line.cash_account_id,
                cash_account_code: line.cash_account_code,
                cash_account_name: line.cash_account_name,
                fund_id: line.fund_id,
                fund_code: line.fund_code,
                fund_name: line.fund_name,
                category_id: line.category_id,
                category_code: line.category_code,
                category_name: line.category_name,
                category_direction: line.category_direction,
                category_scope: line.category_scope,
                debit: line.debit,
                credit: line.credit,
                running_balance: running,
            }
        })
        .collect()
}

#[must_use]
pub fn build_cashbook_report(
    from_date: NaiveDate,
    to_date: NaiveDate,
    cash_account_id: Option<Uuid>,
    fund_id: Option<Uuid>,
    opening_balance: i64,
    lines: Vec<RawCashbookLine>,
) -> CashbookReport {
    let entries = apply_cash_running_balances(opening_balance, lines);
    let total_debit = entries
        .iter()
        .fold(0_i64, |acc, e| acc.saturating_add(e.debit));
    let total_credit = entries
        .iter()
        .fold(0_i64, |acc, e| acc.saturating_add(e.credit));
    let ending_balance = opening_balance
        .saturating_add(total_debit)
        .saturating_sub(total_credit);
    CashbookReport {
        from_date,
        to_date,
        cash_account_id,
        fund_id,
        opening_balance,
        total_debit,
        total_credit,
        ending_balance,
        entries,
    }
}

#[must_use]
pub fn build_fund_cashbook_report(
    from_date: NaiveDate,
    to_date: NaiveDate,
    fund: Option<FundCashbookHeader>,
    opening_balance: i64,
    lines: Vec<RawCashbookLine>,
) -> FundCashbookReport {
    let entries = apply_cash_running_balances(opening_balance, lines);
    let total_debit = entries
        .iter()
        .fold(0_i64, |acc, e| acc.saturating_add(e.debit));
    let total_credit = entries
        .iter()
        .fold(0_i64, |acc, e| acc.saturating_add(e.credit));
    let category_breakdown = aggregate_category_breakdown(&entries);
    let ending_balance = opening_balance
        .saturating_add(total_debit)
        .saturating_sub(total_credit);
    FundCashbookReport {
        from_date,
        to_date,
        fund,
        opening_balance,
        total_debit,
        total_credit,
        ending_balance,
        category_breakdown,
        entries,
    }
}

fn aggregate_category_breakdown(entries: &[CashbookEntry]) -> Vec<FundCashbookCategoryBreakdown> {
    let mut groups: HashMap<Option<Uuid>, FundCashbookCategoryBreakdown> = HashMap::new();
    for entry in entries {
        let net_delta = entry.debit.saturating_sub(entry.credit);
        groups
            .entry(entry.category_id)
            .and_modify(|item| {
                item.debit = item.debit.saturating_add(entry.debit);
                item.credit = item.credit.saturating_add(entry.credit);
                item.net = item.net.saturating_add(net_delta);
            })
            .or_insert_with(|| FundCashbookCategoryBreakdown {
                category_id: entry.category_id,
                category_code: entry.category_code.clone(),
                category_name: entry
                    .category_name
                    .clone()
                    .unwrap_or_else(|| UNCATEGORIZED_LABEL.to_owned()),
                direction: entry.category_direction,
                scope: entry.category_scope,
                debit: entry.debit,
                credit: entry.credit,
                net: net_delta,
            });
    }
    let mut breakdown: Vec<FundCashbookCategoryBreakdown> = groups.into_values().collect();
    breakdown.sort_by(|left, right| {
        left.category_id
            .is_none()
            .cmp(&right.category_id.is_none())
            .then_with(|| {
                let dl = left.direction.map_or("", CategoryDirection::as_str);
                let dr = right.direction.map_or("", CategoryDirection::as_str);
                dl.cmp(dr)
            })
            .then_with(|| {
                left.category_code
                    .as_deref()
                    .unwrap_or("")
                    .cmp(right.category_code.as_deref().unwrap_or(""))
            })
            .then_with(|| left.category_id.cmp(&right.category_id))
    });
    breakdown
}
