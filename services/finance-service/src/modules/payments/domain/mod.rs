mod policy;
mod void_policy;

use jiff::Timestamp;
use jiff::civil::Date;
use uuid::Uuid;

pub use policy::{
    build_bill_payment_journal_lines, validate_allocation_inputs, validate_create_payment,
    validate_optional_note, validate_void_reason,
};
pub use void_policy::{
    assert_not_in_locked_deposit, assert_payment_voidable, assert_proof_attachable_status,
    build_void_payment_bill_updates,
};

use crate::modules::bills::{BillItemRow, BillPaidUpdate, BillRow};
use crate::modules::cash_accounts::CashAccountRow;
use crate::shared::enums::{CashierDepositStatus, PaymentMethod, PaymentStatus};

pub const MAX_NOTE_LEN: usize = 1000;
pub const MAX_VOID_REASON_LEN: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentProofFileRow {
    pub id: Uuid,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub storage_key: String,
    pub uploaded_by_id: Uuid,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentAllocationRow {
    pub id: Uuid,
    pub payment_id: Uuid,
    pub bill_id: Uuid,
    pub bill_item_id: Uuid,
    pub amount: i64,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentRow {
    pub id: Uuid,
    pub receipt_number: String,
    pub payment_date: Date,
    pub payer_user_id: Uuid,
    pub cash_account_id: Uuid,
    pub payment_method: PaymentMethod,
    pub total_amount: i64,
    pub proof_file_id: Option<Uuid>,
    pub proof_file: Option<PaymentProofFileRow>,
    pub note: Option<String>,
    pub status: PaymentStatus,
    pub void_reason: Option<String>,
    pub voided_by_id: Option<Uuid>,
    pub voided_at: Option<Timestamp>,
    pub received_by_id: Uuid,
    pub journal_entry_id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub allocations: Vec<PaymentAllocationRow>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PayerPaymentSummary {
    pub total_posted_amount: i64,
    pub posted_count: i64,
    pub voided_count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveDepositRef {
    pub deposit_number: String,
    pub status: CashierDepositStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentAllocationInput {
    pub bill_id: Uuid,
    pub bill_item_id: Uuid,
    pub amount: i64,
}

#[derive(Debug, Clone)]
pub struct CreatePaymentInTxInput {
    pub payer_user_id: Uuid,
    pub payment_date: Date,
    pub cash_account_id: Uuid,
    pub payment_method: PaymentMethod,
    pub allocations: Vec<PaymentAllocationInput>,
    pub proof_file_id: Option<Uuid>,
    pub note: Option<String>,
    pub actor_id: Uuid,
}

#[derive(Debug, Clone)]
pub struct ResolvedPaymentAllocation {
    pub bill: BillRow,
    pub item: BillItemRow,
    pub amount: i64,
}

#[derive(Debug, Clone)]
pub struct ValidatedPaymentCreation {
    pub cash_account: CashAccountRow,
    pub payer_name_snapshot: String,
    pub total_amount: i64,
    pub resolved_allocations: Vec<ResolvedPaymentAllocation>,
    pub bill_updates: Vec<BillPaidUpdate>,
}
