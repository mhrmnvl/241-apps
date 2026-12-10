use std::collections::HashMap;

use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

use crate::shared::enums::{DocPrefix, JournalSourceType, JournalStatus};

#[derive(Debug, Clone)]
pub struct PostJournalLineInput {
    pub account_id: Uuid,
    pub fund_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub debit: i64,
    pub credit: i64,
    pub memo: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub enum BalanceCheckMode {
    #[default]
    None,
    Auto,
    Explicit {
        cash_account_ids: Vec<Uuid>,
        fund_ids: Vec<Uuid>,
    },
}

#[derive(Debug, Clone)]
pub struct PostJournalInput {
    pub entry_date: NaiveDate,
    pub description: String,
    pub source_type: JournalSourceType,
    pub source_id: Option<Uuid>,
    pub source_ref: Option<String>,
    pub created_by: Uuid,
    pub entry_number: Option<String>,
    pub doc_prefix: Option<DocPrefix>,
    pub lines: Vec<PostJournalLineInput>,
    pub check_balances: BalanceCheckMode,
}

#[derive(Debug, Clone)]
pub struct ReverseJournalInput {
    pub journal_entry_id: Uuid,
    pub reversed_by: Uuid,
    pub reversal_date: Option<NaiveDate>,
    pub description: Option<String>,
    pub check_balances: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostedJournalLine {
    pub id: Uuid,
    pub line_order: i32,
    pub account_id: Uuid,
    pub fund_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub debit: i64,
    pub credit: i64,
    pub memo: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostedJournal {
    pub id: Uuid,
    pub entry_number: String,
    pub entry_date: NaiveDate,
    pub description: String,
    pub source_type: JournalSourceType,
    pub source_id: Option<Uuid>,
    pub source_ref: Option<String>,
    pub status: JournalStatus,
    pub reverses_entry_id: Option<Uuid>,
    pub reversed_by_entry_id: Option<Uuid>,
    pub created_by: Uuid,
    pub created_at: DateTime<Utc>,
    pub lines: Vec<PostedJournalLine>,
}

#[derive(Debug, Clone, Default)]
pub struct BalancesSnapshot {
    pub cash_account_balances: HashMap<Uuid, i64>,
    pub fund_cash_balances: HashMap<Uuid, i64>,
}

#[derive(Debug, Clone)]
pub(super) struct AccountRuleWithCash {
    pub id: Uuid,
    pub is_posting: bool,
    pub is_active: bool,
    pub cash_account_id: Option<Uuid>,
}
