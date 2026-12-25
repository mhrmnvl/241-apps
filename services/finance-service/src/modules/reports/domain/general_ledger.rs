use jiff::civil::Date;
use uuid::Uuid;

use super::types::{GeneralLedgerAccount, GeneralLedgerEntry, GeneralLedgerReport};
use crate::shared::enums::{AccountType, JournalSourceType, JournalStatus, NormalBalance};

#[derive(Debug, Clone)]
pub(crate) struct RawGeneralLedgerLine {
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
}

#[derive(Debug, Clone)]
pub(crate) struct RawGeneralLedgerAccountInput {
    pub account_id: Uuid,
    pub account_code: String,
    pub account_name: String,
    pub account_type: AccountType,
    pub normal_balance: NormalBalance,
    pub opening_debit: i64,
    pub opening_credit: i64,
    pub lines: Vec<RawGeneralLedgerLine>,
}

fn signed_account_delta(normal_balance: NormalBalance, debit: i64, credit: i64) -> i64 {
    match normal_balance {
        NormalBalance::Debit => debit.saturating_sub(credit),
        NormalBalance::Credit => credit.saturating_sub(debit),
    }
}

fn map_gl_entry(line: RawGeneralLedgerLine, running_balance: i64) -> GeneralLedgerEntry {
    GeneralLedgerEntry {
        journal_entry_id: line.journal_entry_id,
        entry_number: line.entry_number,
        entry_date: line.entry_date,
        source_type: line.source_type,
        status: line.status,
        description: line.description,
        memo: line.memo,
        fund_id: line.fund_id,
        fund_code: line.fund_code,
        fund_name: line.fund_name,
        debit: line.debit,
        credit: line.credit,
        running_balance,
    }
}

fn build_account_ledger(account: RawGeneralLedgerAccountInput) -> GeneralLedgerAccount {
    let opening_balance = signed_account_delta(
        account.normal_balance,
        account.opening_debit,
        account.opening_credit,
    );
    let mut running = opening_balance;
    let entries: Vec<GeneralLedgerEntry> = account
        .lines
        .into_iter()
        .map(|line| {
            running = running.saturating_add(signed_account_delta(
                account.normal_balance,
                line.debit,
                line.credit,
            ));
            map_gl_entry(line, running)
        })
        .collect();
    let total_debit = entries
        .iter()
        .fold(0_i64, |acc, e| acc.saturating_add(e.debit));
    let total_credit = entries
        .iter()
        .fold(0_i64, |acc, e| acc.saturating_add(e.credit));
    let ending_balance = opening_balance.saturating_add(signed_account_delta(
        account.normal_balance,
        total_debit,
        total_credit,
    ));
    GeneralLedgerAccount {
        account_id: account.account_id,
        account_code: account.account_code,
        account_name: account.account_name,
        account_type: account.account_type,
        normal_balance: account.normal_balance,
        opening_balance,
        total_debit,
        total_credit,
        ending_balance,
        entries,
    }
}

#[must_use]
pub(crate) fn build_general_ledger_report(
    from_date: Date,
    to_date: Date,
    account_id: Option<Uuid>,
    fund_id: Option<Uuid>,
    raw_accounts: Vec<RawGeneralLedgerAccountInput>,
) -> GeneralLedgerReport {
    let accounts = raw_accounts.into_iter().map(build_account_ledger).collect();
    GeneralLedgerReport {
        from_date,
        to_date,
        account_id,
        fund_id,
        accounts,
    }
}
