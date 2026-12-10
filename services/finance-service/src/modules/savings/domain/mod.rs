mod balance_policy;
mod policy;

use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

pub use balance_policy::{
    build_savings_deposit_journal_lines, build_savings_withdrawal_journal_lines,
    compute_savings_running_balances,
};
pub use policy::{
    assert_not_in_locked_deposit, assert_savings_tx_voidable, validate_optional_note,
    validate_savings_deposit_context, validate_savings_withdrawal_context, validate_search_term,
    validate_void_reason,
};

use crate::modules::accounts::AccountRow;
use crate::modules::cash_accounts::CashAccountRow;
use crate::modules::funds::FundRow;
use crate::shared::enums::{CashierDepositStatus, SavingsTxStatus, SavingsTxType};

pub const MAX_NOTE_LEN: usize = 1000;
pub const MAX_VOID_REASON_LEN: usize = 500;
pub const MAX_SEARCH_LEN: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavingsAccountRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub current_balance: i64,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavingsTransactionRow {
    pub id: Uuid,
    pub slip_number: String,
    pub savings_account_id: Uuid,
    pub transaction_date: NaiveDate,
    pub tx_type: SavingsTxType,
    pub cash_account_id: Uuid,
    pub amount: i64,
    pub balance_after: i64,
    pub note: Option<String>,
    pub status: SavingsTxStatus,
    pub void_reason: Option<String>,
    pub processed_by: Uuid,
    pub journal_entry_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveSavingsDepositRef {
    pub deposit_number: String,
    pub status: CashierDepositStatus,
}

#[derive(Debug, Clone)]
pub struct SavingsContextInput {
    pub account: Option<SavingsAccountRow>,
    pub cash_account: Option<CashAccountRow>,
    pub savings_fund: Option<FundRow>,
    pub savings_liability_account: Option<AccountRow>,
    pub amount: i64,
}

#[derive(Debug, Clone)]
pub struct ValidatedSavingsRefs {
    pub account: SavingsAccountRow,
    pub cash_account: CashAccountRow,
    pub savings_fund: FundRow,
    pub savings_liability_account: AccountRow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PostedSavingsTxEntry {
    pub id: Uuid,
    pub tx_type: SavingsTxType,
    pub amount: i64,
    pub balance_after: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunningBalanceChange {
    pub id: Uuid,
    pub balance_after: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunningBalanceResult {
    pub changed_updates: Vec<RunningBalanceChange>,
    pub final_balance: i64,
}
