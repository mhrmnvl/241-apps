pub(super) mod proof_repo;
pub(super) mod reader;
mod summary_reader;
pub(super) mod writer;

use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::pagination::SortOrder;
use sqlx::FromRow;
use uuid::Uuid;

pub use reader::list_payments_for_payer;
pub use summary_reader::get_payer_payment_summary;

use crate::modules::payments::domain::{PaymentAllocationRow, PaymentProofFileRow, PaymentRow};
use crate::modules::payments::dto::PaymentSortBy;
use crate::shared::enums::{PaymentMethod, PaymentStatus};

pub(super) const SELECT_PAYMENT_JOIN_SQL: &str = "\
    SELECT sp.id, sp.receipt_number, sp.payment_date, sp.payer_user_id, sp.cash_account_id, \
           sp.payment_method, sp.total_amount, sp.proof_file_id, sp.note, sp.status, \
           sp.void_reason, sp.voided_by_id, sp.voided_at, sp.received_by_id, sp.journal_entry_id, sp.created_at, sp.updated_at, \
           pf.id AS pf_id, pf.original_name AS pf_original_name, pf.mime_type AS pf_mime_type, \
           pf.size_bytes AS pf_size_bytes, pf.storage_key AS pf_storage_key, \
           pf.uploaded_by_id AS pf_uploaded_by_id, pf.created_at AS pf_created_at \
    FROM student_payments sp \
    LEFT JOIN finance_proof_files pf ON pf.id = sp.proof_file_id";

pub(super) const ALLOC_COLS: &str = "id, payment_id, bill_id, bill_item_id, amount, created_at";

#[derive(FromRow)]
pub(super) struct PaymentJoinRow {
    pub id: Uuid,
    pub receipt_number: String,
    pub payment_date: jiff_sqlx::Date,
    pub payer_user_id: Uuid,
    pub cash_account_id: Uuid,
    pub payment_method: String,
    pub total_amount: i64,
    pub proof_file_id: Option<Uuid>,
    pub note: Option<String>,
    pub status: String,
    pub void_reason: Option<String>,
    pub voided_by_id: Option<Uuid>,
    pub voided_at: Option<jiff_sqlx::Timestamp>,
    pub received_by_id: Uuid,
    pub journal_entry_id: Uuid,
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

#[derive(FromRow)]
pub(super) struct AllocationDbRow {
    pub id: Uuid,
    pub payment_id: Uuid,
    pub bill_id: Uuid,
    pub bill_item_id: Uuid,
    pub amount: i64,
    pub created_at: jiff_sqlx::Timestamp,
}

impl From<AllocationDbRow> for PaymentAllocationRow {
    fn from(row: AllocationDbRow) -> Self {
        Self {
            id: row.id,
            payment_id: row.payment_id,
            bill_id: row.bill_id,
            bill_item_id: row.bill_item_id,
            amount: row.amount,
            created_at: row.created_at.to_jiff(),
        }
    }
}

impl PaymentJoinRow {
    fn take_proof_file(&mut self) -> Option<PaymentProofFileRow> {
        Some(PaymentProofFileRow {
            id: self.pf_id?,
            original_name: self.pf_original_name.take()?,
            mime_type: self.pf_mime_type.take()?,
            size_bytes: self.pf_size_bytes?,
            storage_key: self.pf_storage_key.take()?,
            uploaded_by_id: self.pf_uploaded_by_id?,
            created_at: (self.pf_created_at?).to_jiff(),
        })
    }

    pub(super) fn into_payment_row(
        mut self,
        allocations: Vec<PaymentAllocationRow>,
    ) -> Result<PaymentRow, AppError> {
        let payment_method: PaymentMethod = self
            .payment_method
            .parse()
            .map_err(|err| AppError::internal(format!("invalid payment_method: {err}")))?;
        let status: PaymentStatus = self
            .status
            .parse()
            .map_err(|err| AppError::internal(format!("invalid payment status: {err}")))?;
        let proof_file = self.take_proof_file();
        Ok(PaymentRow {
            id: self.id,
            receipt_number: self.receipt_number,
            payment_date: self.payment_date.to_jiff(),
            payer_user_id: self.payer_user_id,
            cash_account_id: self.cash_account_id,
            payment_method,
            total_amount: self.total_amount,
            proof_file_id: self.proof_file_id,
            proof_file,
            note: self.note,
            status,
            void_reason: self.void_reason,
            voided_by_id: self.voided_by_id,
            voided_at: self.voided_at.map(jiff_sqlx::Timestamp::to_jiff),
            received_by_id: self.received_by_id,
            journal_entry_id: self.journal_entry_id,
            created_at: self.created_at.to_jiff(),
            updated_at: self.updated_at.to_jiff(),
            allocations,
        })
    }
}

pub(in crate::modules::payments) struct ListPaymentsFilter {
    pub limit: i64,
    pub offset: i64,
    pub sort_by: PaymentSortBy,
    pub sort_order: SortOrder,
    pub payer_user_id: Option<Uuid>,
    pub from_date: Option<Date>,
    pub to_date: Option<Date>,
    pub cash_account_id: Option<Uuid>,
    pub status: Option<PaymentStatus>,
    pub grade_payer_ids: Option<Vec<Uuid>>,
    pub search_pattern: Option<String>,
}

pub(in crate::modules::payments) struct CreatePaymentAllocationRepoInput {
    pub id: Uuid,
    pub bill_id: Uuid,
    pub bill_item_id: Uuid,
    pub amount: i64,
}

pub(in crate::modules::payments) struct CreatePaymentRepoInput {
    pub id: Uuid,
    pub receipt_number: String,
    pub payment_date: Date,
    pub payer_user_id: Uuid,
    pub cash_account_id: Uuid,
    pub payment_method: PaymentMethod,
    pub total_amount: i64,
    pub proof_file_id: Option<Uuid>,
    pub note: Option<String>,
    pub received_by_id: Uuid,
    pub journal_entry_id: Uuid,
    pub allocations: Vec<CreatePaymentAllocationRepoInput>,
}
