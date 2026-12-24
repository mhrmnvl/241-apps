mod policy;

use jiff::Timestamp;
use jiff::civil::Date;
use uuid::Uuid;

pub(crate) use policy::{
    assert_pending_status, normalize_search_pattern, resolve_override_note, sort_bank_accounts,
    validate_create_bills, validate_create_items, validate_optional_note,
    validate_rejection_reason, validate_target_bank_account,
};

use crate::shared::enums::{PayerKind, TransferConfirmationStatus};

pub(crate) const MAX_NOTE_LEN: usize = 1000;
pub(crate) const MAX_REJECTION_REASON_LEN: usize = 500;
pub(crate) const MAX_SEARCH_LEN: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TransferConfirmationProofFileRow {
    pub id: Uuid,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub storage_key: String,
    pub uploaded_by: Uuid,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TransferConfirmationItemRow {
    pub id: Uuid,
    pub confirmation_id: Uuid,
    pub bill_id: Uuid,
    pub bill_number: String,
    pub bill_item_id: Uuid,
    pub bill_item_description: String,
    pub amount: i64,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TransferConfirmationRow {
    pub id: Uuid,
    pub confirmation_number: String,
    pub payer_user_id: Uuid,
    pub payer_kind: Option<PayerKind>,
    pub payer_name: String,
    pub payer_code: String,
    pub target_cash_account_id: Uuid,
    pub target_cash_account_name: String,
    pub target_bank_name: Option<String>,
    pub target_account_number: Option<String>,
    pub transfer_date: Date,
    pub amount: i64,
    pub proof_file_id: Uuid,
    pub proof_file: TransferConfirmationProofFileRow,
    pub note: Option<String>,
    pub status: TransferConfirmationStatus,
    pub rejection_reason: Option<String>,
    pub reviewed_by: Option<Uuid>,
    pub reviewed_at: Option<Timestamp>,
    pub student_payment_id: Option<Uuid>,
    pub student_payment_receipt_number: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub items: Vec<TransferConfirmationItemRow>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TransferConfirmationItemInput {
    pub bill_id: Uuid,
    pub bill_item_id: Uuid,
    pub amount: i64,
}
