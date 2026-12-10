use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

use crate::modules::cash_accounts::CashAccountRow;
use crate::modules::funds::{CategoryRow, FundRow};
use crate::shared::enums::{CashTransactionStatus, CashierDepositStatus, CategoryDirection};

pub const MAX_DESCRIPTION_LEN: usize = 1000;
pub const MAX_COUNTERPARTY_LEN: usize = 150;
pub const MAX_REASON_LEN: usize = 500;
pub const MAX_SEARCH_LEN: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinanceProofFileRecord {
    pub id: Uuid,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub storage_key: String,
    pub uploaded_by: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CashTransactionRecord {
    pub id: Uuid,
    pub document_number: String,
    pub direction: CategoryDirection,
    pub transaction_date: NaiveDate,
    pub cash_account_id: Uuid,
    pub fund_id: Uuid,
    pub category_id: Uuid,
    pub amount: i64,
    pub description: String,
    pub counterparty: Option<String>,
    pub proof_file_id: Option<Uuid>,
    pub proof_file: Option<FinanceProofFileRecord>,
    pub status: CashTransactionStatus,
    pub budget_warning_confirmed: bool,
    pub created_by: Uuid,
    pub submitted_at: Option<DateTime<Utc>>,
    pub approved_by: Option<Uuid>,
    pub approved_at: Option<DateTime<Utc>>,
    pub rejection_reason: Option<String>,
    pub void_reason: Option<String>,
    pub journal_entry_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveDepositRef {
    pub deposit_number: String,
    pub status: CashierDepositStatus,
}

#[derive(Debug)]
pub struct CashTxRefsInput<'a> {
    pub direction: CategoryDirection,
    pub amount: i64,
    pub description: &'a str,
    pub counterparty: Option<&'a str>,
    pub cash_account: Option<CashAccountRow>,
    pub fund: Option<FundRow>,
    pub category: Option<CategoryRow>,
}

#[derive(Debug)]
pub struct ValidatedCashTxRefs {
    pub cash_account: CashAccountRow,
    pub fund: FundRow,
    pub category: CategoryRow,
    pub description: String,
    pub counterparty: Option<String>,
}

#[derive(Debug)]
pub struct CashTxJournalInput {
    pub direction: CategoryDirection,
    pub cash_coa_account_id: Uuid,
    pub category_coa_account_id: Uuid,
    pub fund_id: Uuid,
    pub category_id: Uuid,
    pub amount: i64,
    pub description: String,
    pub counterparty: Option<String>,
}
