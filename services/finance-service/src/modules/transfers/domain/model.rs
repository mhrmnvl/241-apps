use jiff::Timestamp;
use jiff::civil::Date;
use uuid::Uuid;

use crate::modules::accounts::AccountRow;
use crate::modules::funds::FundRow;
use crate::shared::enums::TransferStatus;

pub const MAX_DESCRIPTION_LEN: usize = 1000;
pub const MAX_REASON_LEN: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CashTransferRecord {
    pub id: Uuid,
    pub document_number: String,
    pub transfer_date: Date,
    pub from_cash_account_id: Uuid,
    pub to_cash_account_id: Uuid,
    pub fund_id: Uuid,
    pub amount: i64,
    pub description: String,
    pub status: TransferStatus,
    pub created_by_id: Uuid,
    pub void_reason: Option<String>,
    pub voided_by_id: Option<Uuid>,
    pub voided_at: Option<Timestamp>,
    pub journal_entry_id: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FundTransferRecord {
    pub id: Uuid,
    pub document_number: String,
    pub transfer_date: Date,
    pub cash_account_id: Uuid,
    pub from_fund_id: Uuid,
    pub to_fund_id: Uuid,
    pub amount: i64,
    pub description: String,
    pub status: TransferStatus,
    pub created_by_id: Uuid,
    pub void_reason: Option<String>,
    pub voided_by_id: Option<Uuid>,
    pub voided_at: Option<Timestamp>,
    pub journal_entry_id: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug)]
pub struct FundTransferJournalInput<'a> {
    pub cash_coa_id: Uuid,
    pub from_fund: &'a FundRow,
    pub to_fund: &'a FundRow,
    pub amount: i64,
    pub description: String,
    pub unrestricted_account: Option<&'a AccountRow>,
    pub restricted_account: Option<&'a AccountRow>,
}
