use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::actor_names;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::cash_accounts::CashAccountRow;
use crate::modules::transfer_confirmations::domain::{
    TransferConfirmationItemRow, TransferConfirmationProofFileRow, TransferConfirmationRow,
};
use crate::shared::enums::{PayerKind, TransferConfirmationStatus};

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TransferConfirmationItemInputDto {
    pub bill_id: Uuid,
    pub bill_item_id: Uuid,
    pub amount: i64,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListMeTransferConfirmationsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub status: Option<TransferConfirmationStatus>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListTransferConfirmationsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub status: Option<TransferConfirmationStatus>,
    pub target_cash_account_id: Option<Uuid>,
    pub payer_user_id: Option<Uuid>,
    pub from_date: Option<Date>,
    pub to_date: Option<Date>,
    pub search: Option<String>,
}

#[expect(dead_code, reason = "multipart schema for OpenAPI generation")]
#[derive(ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateMeTransferConfirmationForm {
    pub target_cash_account_id: Uuid,
    pub transfer_date: Date,
    pub items: String,
    pub note: Option<String>,
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ApproveTransferConfirmationRequest {
    #[serde(default)]
    pub cash_account_id: Option<Uuid>,
    #[serde(default)]
    pub payment_date: Option<Date>,
    #[serde(default)]
    pub allocations: Option<Vec<TransferConfirmationItemInputDto>>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub note: PatchField<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RejectTransferConfirmationRequest {
    pub rejection_reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MeBankAccountDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub bank_name: Option<String>,
    pub account_number: Option<String>,
    pub account_holder: Option<String>,
    pub is_default: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TransferConfirmationProofFileDto {
    pub id: Uuid,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TransferConfirmationItemDto {
    pub id: Uuid,
    pub bill_id: Uuid,
    pub bill_number: String,
    pub bill_item_id: Uuid,
    pub bill_item_description: String,
    pub amount: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TransferConfirmationDto {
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
    pub proof_file: TransferConfirmationProofFileDto,
    pub note: Option<String>,
    pub status: TransferConfirmationStatus,
    pub rejection_reason: Option<String>,
    pub reviewed_by_id: Option<Uuid>,
    pub reviewed_by_name: Option<String>,
    pub reviewed_at: Option<Timestamp>,
    pub student_payment_id: Option<Uuid>,
    pub student_payment_receipt_number: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub items: Vec<TransferConfirmationItemDto>,
}

actor_names!(TransferConfirmationDto { reviewed_by_id => reviewed_by_name });

impl From<CashAccountRow> for MeBankAccountDto {
    fn from(row: CashAccountRow) -> Self {
        Self {
            id: row.id,
            code: row.code,
            name: row.name,
            bank_name: row.bank_name,
            account_number: row.account_number,
            account_holder: row.account_holder,
            is_default: row.is_default,
        }
    }
}

impl From<TransferConfirmationProofFileRow> for TransferConfirmationProofFileDto {
    fn from(row: TransferConfirmationProofFileRow) -> Self {
        Self {
            id: row.id,
            original_name: row.original_name,
            mime_type: row.mime_type,
            size_bytes: row.size_bytes,
            created_at: row.created_at,
        }
    }
}

impl From<TransferConfirmationItemRow> for TransferConfirmationItemDto {
    fn from(row: TransferConfirmationItemRow) -> Self {
        Self {
            id: row.id,
            bill_id: row.bill_id,
            bill_number: row.bill_number,
            bill_item_id: row.bill_item_id,
            bill_item_description: row.bill_item_description,
            amount: row.amount,
        }
    }
}

impl From<TransferConfirmationRow> for TransferConfirmationDto {
    fn from(row: TransferConfirmationRow) -> Self {
        Self {
            id: row.id,
            confirmation_number: row.confirmation_number,
            payer_user_id: row.payer_user_id,
            payer_kind: row.payer_kind,
            payer_name: row.payer_name,
            payer_code: row.payer_code,
            target_cash_account_id: row.target_cash_account_id,
            target_cash_account_name: row.target_cash_account_name,
            target_bank_name: row.target_bank_name,
            target_account_number: row.target_account_number,
            transfer_date: row.transfer_date,
            amount: row.amount,
            proof_file_id: row.proof_file_id,
            proof_file: TransferConfirmationProofFileDto::from(row.proof_file),
            note: row.note,
            status: row.status,
            rejection_reason: row.rejection_reason,
            reviewed_by_id: row.reviewed_by_id,
            reviewed_by_name: None,
            reviewed_at: row.reviewed_at,
            student_payment_id: row.student_payment_id,
            student_payment_receipt_number: row.student_payment_receipt_number,
            created_at: row.created_at,
            updated_at: row.updated_at,
            items: row
                .items
                .into_iter()
                .map(TransferConfirmationItemDto::from)
                .collect(),
        }
    }
}
