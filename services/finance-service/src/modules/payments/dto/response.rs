use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::actor_names;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::payments::domain::{PaymentAllocationRow, PaymentProofFileRow, PaymentRow};
use crate::platform::identity_lookup::SchoolProfileRef;
use crate::shared::enums::{BillStatus, PayerKind, PaymentMethod, PaymentStatus};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PaymentProofFileDto {
    pub id: Uuid,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub storage_key: String,
    pub uploaded_by_id: Uuid,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentPaymentAllocationDto {
    pub id: Uuid,
    pub payment_id: Uuid,
    pub bill_id: Uuid,
    pub bill_item_id: Uuid,
    pub amount: i64,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentPaymentDto {
    pub id: Uuid,
    pub receipt_number: String,
    pub payment_date: Date,
    pub payer_user_id: Uuid,
    pub cash_account_id: Uuid,
    pub payment_method: PaymentMethod,
    pub total_amount: i64,
    pub proof_file_id: Option<Uuid>,
    pub proof_file: Option<PaymentProofFileDto>,
    pub note: Option<String>,
    pub status: PaymentStatus,
    pub void_reason: Option<String>,
    pub voided_by_id: Option<Uuid>,
    pub voided_by_name: Option<String>,
    pub voided_at: Option<Timestamp>,
    pub received_by_id: Uuid,
    pub received_by_name: Option<String>,
    pub journal_entry_id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub allocations: Vec<StudentPaymentAllocationDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PaymentReceiptItemDto {
    pub allocation_id: Uuid,
    pub bill_id: Uuid,
    pub bill_number: String,
    pub bill_item_id: Uuid,
    pub description: String,
    pub amount: i64,
    pub bill_item_total_amount: i64,
    pub bill_item_paid_amount: i64,
    pub bill_item_remaining_amount: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PaymentReceiptBillDto {
    pub bill_id: Uuid,
    pub bill_number: String,
    pub total_amount: i64,
    pub waived_amount: i64,
    pub written_off_amount: i64,
    pub paid_amount: i64,
    pub remaining_amount: i64,
    pub status: BillStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PaymentReceiptDto {
    pub school: SchoolProfileRef,
    pub payment_id: Uuid,
    pub receipt_number: String,
    pub payment_date: Date,
    pub payer_user_id: Uuid,
    pub payer_kind: Option<PayerKind>,
    pub payer_name: String,
    pub payer_code: String,
    pub cash_account_id: Uuid,
    pub cash_account_name: Option<String>,
    pub payment_method: PaymentMethod,
    pub total_amount: i64,
    pub remaining_amount: i64,
    pub status: PaymentStatus,
    pub note: Option<String>,
    pub void_reason: Option<String>,
    pub voided_by_id: Option<Uuid>,
    pub voided_by_name: Option<String>,
    pub voided_at: Option<Timestamp>,
    pub received_by_id: Uuid,
    pub received_by_name: Option<String>,
    pub journal_entry_id: Uuid,
    pub created_at: Timestamp,
    pub items: Vec<PaymentReceiptItemDto>,
    pub bills: Vec<PaymentReceiptBillDto>,
}

actor_names!(StudentPaymentDto { received_by_id => received_by_name, voided_by_id => voided_by_name });
actor_names!(PaymentReceiptDto { received_by_id => received_by_name, voided_by_id => voided_by_name });

impl From<PaymentProofFileRow> for PaymentProofFileDto {
    fn from(file: PaymentProofFileRow) -> Self {
        Self {
            id: file.id,
            original_name: file.original_name,
            mime_type: file.mime_type,
            size_bytes: file.size_bytes,
            storage_key: file.storage_key,
            uploaded_by_id: file.uploaded_by_id,
            created_at: file.created_at,
        }
    }
}

impl From<PaymentAllocationRow> for StudentPaymentAllocationDto {
    fn from(alloc: PaymentAllocationRow) -> Self {
        Self {
            id: alloc.id,
            payment_id: alloc.payment_id,
            bill_id: alloc.bill_id,
            bill_item_id: alloc.bill_item_id,
            amount: alloc.amount,
            created_at: alloc.created_at,
        }
    }
}

impl From<PaymentRow> for StudentPaymentDto {
    fn from(payment: PaymentRow) -> Self {
        Self {
            id: payment.id,
            receipt_number: payment.receipt_number,
            payment_date: payment.payment_date,
            payer_user_id: payment.payer_user_id,
            cash_account_id: payment.cash_account_id,
            payment_method: payment.payment_method,
            total_amount: payment.total_amount,
            proof_file_id: payment.proof_file_id,
            proof_file: payment.proof_file.map(PaymentProofFileDto::from),
            note: payment.note,
            status: payment.status,
            void_reason: payment.void_reason,
            voided_by_id: payment.voided_by_id,
            voided_by_name: None,
            voided_at: payment.voided_at,
            received_by_id: payment.received_by_id,
            received_by_name: None,
            journal_entry_id: payment.journal_entry_id,
            created_at: payment.created_at,
            updated_at: payment.updated_at,
            allocations: payment
                .allocations
                .into_iter()
                .map(StudentPaymentAllocationDto::from)
                .collect(),
        }
    }
}
