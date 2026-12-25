pub(super) mod proof_repo;
pub(super) mod reader;
pub(super) mod writer;

use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::pagination::SortOrder;
use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::cash_transactions::domain::{CashTransactionRecord, FinanceProofFileRecord};
use crate::modules::cash_transactions::dto::CashTransactionSortBy;
use crate::shared::enums::{CashTransactionStatus, CategoryDirection};

pub(super) const SELECT_JOIN_SQL: &str = "\
    SELECT ct.id, ct.document_number, ct.direction, ct.transaction_date, \
           ct.cash_account_id, ct.fund_id, ct.category_id, ct.amount, \
           ct.description, ct.counterparty, ct.proof_file_id, ct.status, \
           ct.budget_warning_confirmed, ct.created_by_id, ct.submitted_at, \
           ct.approved_by_id, ct.approved_at, ct.rejection_reason, ct.void_reason, \
           ct.voided_by_id, ct.voided_at, \
           ct.journal_entry_id, ct.created_at, ct.updated_at, \
           pf.id AS pf_id, pf.original_name AS pf_original_name, \
           pf.mime_type AS pf_mime_type, pf.size_bytes AS pf_size_bytes, \
           pf.storage_key AS pf_storage_key, pf.uploaded_by_id AS pf_uploaded_by_id, \
           pf.created_at AS pf_created_at \
    FROM cash_transactions ct \
    LEFT JOIN finance_proof_files pf ON pf.id = ct.proof_file_id";

pub(super) struct ListCashTransactionsFilter {
    pub limit: i64,
    pub offset: i64,
    pub sort_by: CashTransactionSortBy,
    pub sort_order: SortOrder,
    pub from_date: Option<Date>,
    pub to_date: Option<Date>,
    pub direction: Option<CategoryDirection>,
    pub status: Option<CashTransactionStatus>,
    pub cash_account_id: Option<Uuid>,
    pub fund_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub search_pattern: Option<String>,
}

#[derive(FromRow)]
pub(super) struct CashTransactionJoinRow {
    pub id: Uuid,
    pub document_number: String,
    pub direction: String,
    pub transaction_date: jiff_sqlx::Date,
    pub cash_account_id: Uuid,
    pub fund_id: Uuid,
    pub category_id: Uuid,
    pub amount: i64,
    pub description: String,
    pub counterparty: Option<String>,
    pub proof_file_id: Option<Uuid>,
    pub status: String,
    pub budget_warning_confirmed: bool,
    pub created_by_id: Uuid,
    pub submitted_at: Option<jiff_sqlx::Timestamp>,
    pub approved_by_id: Option<Uuid>,
    pub approved_at: Option<jiff_sqlx::Timestamp>,
    pub rejection_reason: Option<String>,
    pub void_reason: Option<String>,
    pub voided_by_id: Option<Uuid>,
    pub voided_at: Option<jiff_sqlx::Timestamp>,
    pub journal_entry_id: Option<Uuid>,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
    pub pf_id: Option<Uuid>,
    pub pf_original_name: Option<String>,
    pub pf_mime_type: Option<String>,
    pub pf_size_bytes: Option<i32>,
    pub pf_storage_key: Option<String>,
    pub pf_uploaded_by_id: Option<Uuid>,
    pub pf_created_at: Option<jiff_sqlx::Timestamp>,
}

impl CashTransactionJoinRow {
    fn take_proof_file(&mut self) -> Option<FinanceProofFileRecord> {
        Some(FinanceProofFileRecord {
            id: self.pf_id.take()?,
            original_name: self.pf_original_name.take()?,
            mime_type: self.pf_mime_type.take()?,
            size_bytes: self.pf_size_bytes.take()?,
            storage_key: self.pf_storage_key.take()?,
            uploaded_by_id: self.pf_uploaded_by_id.take()?,
            created_at: (self.pf_created_at.take()?).to_jiff(),
        })
    }
}

impl TryFrom<CashTransactionJoinRow> for CashTransactionRecord {
    type Error = AppError;

    fn try_from(mut row: CashTransactionJoinRow) -> Result<Self, Self::Error> {
        let direction: CategoryDirection = row
            .direction
            .parse()
            .map_err(|err| AppError::internal(format!("invalid direction: {err}")))?;
        let status: CashTransactionStatus = row
            .status
            .parse()
            .map_err(|err| AppError::internal(format!("invalid status: {err}")))?;
        let proof_file = row.take_proof_file();
        Ok(Self {
            id: row.id,
            document_number: row.document_number,
            direction,
            transaction_date: row.transaction_date.to_jiff(),
            cash_account_id: row.cash_account_id,
            fund_id: row.fund_id,
            category_id: row.category_id,
            amount: row.amount,
            description: row.description,
            counterparty: row.counterparty,
            proof_file_id: row.proof_file_id,
            proof_file,
            status,
            budget_warning_confirmed: row.budget_warning_confirmed,
            created_by_id: row.created_by_id,
            submitted_at: row.submitted_at.map(jiff_sqlx::Timestamp::to_jiff),
            approved_by_id: row.approved_by_id,
            approved_at: row.approved_at.map(jiff_sqlx::Timestamp::to_jiff),
            rejection_reason: row.rejection_reason,
            void_reason: row.void_reason,
            voided_by_id: row.voided_by_id,
            voided_at: row.voided_at.map(jiff_sqlx::Timestamp::to_jiff),
            journal_entry_id: row.journal_entry_id,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        })
    }
}
