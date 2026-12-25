pub(super) mod reader;
pub(super) mod tx_reader;
pub(super) mod writer;

use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::pagination::SortOrder;
use sqlx::FromRow;
use uuid::Uuid;

pub use reader::{find_account_by_user_id, sum_total_liability};

use crate::modules::savings::domain::{SavingsAccountRow, SavingsTransactionRow};
use crate::modules::savings::dto::{SavingsAccountSortBy, SavingsTxSortBy};
use crate::shared::enums::{SavingsTxStatus, SavingsTxType};

pub(super) const ACCOUNT_COLS: &str =
    "id, user_id, current_balance, is_active, created_at, updated_at";

pub(super) const TX_COLS: &str = "\
    id, slip_number, savings_account_id, transaction_date, type, cash_account_id, \
    amount, balance_after, note, status, void_reason, voided_by_id, voided_at, processed_by_id, journal_entry_id, \
    created_at, updated_at";

#[derive(FromRow)]
pub(super) struct SavingsAccountDbRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub current_balance: i64,
    pub is_active: bool,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

impl From<SavingsAccountDbRow> for SavingsAccountRow {
    fn from(row: SavingsAccountDbRow) -> Self {
        Self {
            id: row.id,
            user_id: row.user_id,
            current_balance: row.current_balance,
            is_active: row.is_active,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        }
    }
}

#[derive(FromRow)]
pub(super) struct SavingsTransactionDbRow {
    pub id: Uuid,
    pub slip_number: String,
    pub savings_account_id: Uuid,
    pub transaction_date: jiff_sqlx::Date,
    #[sqlx(rename = "type")]
    pub tx_type: String,
    pub cash_account_id: Uuid,
    pub amount: i64,
    pub balance_after: i64,
    pub note: Option<String>,
    pub status: String,
    pub void_reason: Option<String>,
    pub voided_by_id: Option<Uuid>,
    pub voided_at: Option<jiff_sqlx::Timestamp>,
    pub processed_by_id: Uuid,
    pub journal_entry_id: Uuid,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

impl TryFrom<SavingsTransactionDbRow> for SavingsTransactionRow {
    type Error = AppError;

    fn try_from(row: SavingsTransactionDbRow) -> Result<Self, Self::Error> {
        let tx_type: SavingsTxType = row
            .tx_type
            .parse()
            .map_err(|err| AppError::internal(format!("invalid savings tx type: {err}")))?;
        let status: SavingsTxStatus = row
            .status
            .parse()
            .map_err(|err| AppError::internal(format!("invalid savings tx status: {err}")))?;
        Ok(Self {
            id: row.id,
            slip_number: row.slip_number,
            savings_account_id: row.savings_account_id,
            transaction_date: row.transaction_date.to_jiff(),
            tx_type,
            cash_account_id: row.cash_account_id,
            amount: row.amount,
            balance_after: row.balance_after,
            note: row.note,
            status,
            void_reason: row.void_reason,
            voided_by_id: row.voided_by_id,
            voided_at: row.voided_at.map(jiff_sqlx::Timestamp::to_jiff),
            processed_by_id: row.processed_by_id,
            journal_entry_id: row.journal_entry_id,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        })
    }
}

pub(in crate::modules::savings) struct ListSavingsAccountsFilter {
    pub limit: i64,
    pub offset: i64,
    pub sort_by: SavingsAccountSortBy,
    pub sort_order: SortOrder,
    pub user_ids: Option<Vec<Uuid>>,
    pub is_active: Option<bool>,
}

pub(in crate::modules::savings) struct ListSavingsTransactionsFilter {
    pub savings_account_id: Uuid,
    pub limit: i64,
    pub offset: i64,
    pub sort_by: SavingsTxSortBy,
    pub sort_order: SortOrder,
    pub tx_type: Option<SavingsTxType>,
    pub status: Option<SavingsTxStatus>,
    pub from_date: Option<Date>,
    pub to_date: Option<Date>,
}

pub(in crate::modules::savings) struct CreateSavingsTxRepoInput {
    pub id: Uuid,
    pub slip_number: String,
    pub savings_account_id: Uuid,
    pub transaction_date: Date,
    pub tx_type: SavingsTxType,
    pub cash_account_id: Uuid,
    pub amount: i64,
    pub balance_after: i64,
    pub note: Option<String>,
    pub processed_by_id: Uuid,
    pub journal_entry_id: Uuid,
}
