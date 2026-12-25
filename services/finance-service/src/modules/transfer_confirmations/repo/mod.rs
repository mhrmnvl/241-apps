pub(in crate::modules::transfer_confirmations) mod reader;
pub(in crate::modules::transfer_confirmations) mod writer;

use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::transfer_confirmations::domain::{
    TransferConfirmationItemRow, TransferConfirmationProofFileRow, TransferConfirmationRow,
};
use crate::shared::enums::{PayerKind, TransferConfirmationStatus};

pub(super) const SELECT_CONFIRMATION_JOIN_SQL: &str = "\
    SELECT \
        tc.id, \
        tc.confirmation_number, \
        tc.payer_user_id, \
        tc.target_cash_account_id, \
        ca.name AS target_cash_account_name, \
        ca.bank_name AS target_bank_name, \
        ca.account_number AS target_account_number, \
        tc.transfer_date, \
        tc.amount, \
        tc.proof_file_id, \
        pf.original_name AS proof_original_name, \
        pf.mime_type AS proof_mime_type, \
        pf.size_bytes AS proof_size_bytes, \
        pf.storage_key AS proof_storage_key, \
        pf.uploaded_by_id AS proof_uploaded_by_id, \
        pf.created_at AS proof_created_at, \
        tc.note, \
        tc.status, \
        tc.rejection_reason, \
        tc.reviewed_by_id, \
        tc.reviewed_at, \
        tc.student_payment_id, \
        sp.receipt_number AS student_payment_receipt_number, \
        tc.created_at, \
        tc.updated_at \
    FROM transfer_confirmations tc \
    JOIN cash_accounts ca ON ca.id = tc.target_cash_account_id \
    JOIN finance_proof_files pf ON pf.id = tc.proof_file_id \
    LEFT JOIN student_payments sp ON sp.id = tc.student_payment_id";

pub(super) const SELECT_ITEMS_SQL: &str = "\
    SELECT \
        tci.id, \
        tci.confirmation_id, \
        tci.bill_id, \
        sb.bill_number, \
        sb.payer_kind, \
        sb.payer_name_snapshot, \
        sb.payer_code_snapshot, \
        tci.bill_item_id, \
        sbi.description AS bill_item_description, \
        tci.amount, \
        tci.created_at \
    FROM transfer_confirmation_items tci \
    JOIN student_bills sb ON sb.id = tci.bill_id \
    JOIN student_bill_items sbi ON sbi.id = tci.bill_item_id \
    WHERE tci.confirmation_id = ANY($1) \
    ORDER BY tci.created_at ASC, tci.id ASC";

pub(in crate::modules::transfer_confirmations) struct ListConfirmationsFilter {
    pub limit: i64,
    pub offset: i64,
    pub payer_user_id: Option<Uuid>,
    pub status: Option<TransferConfirmationStatus>,
    pub target_cash_account_id: Option<Uuid>,
    pub from_date: Option<Date>,
    pub to_date: Option<Date>,
    pub search_pattern: Option<String>,
}

pub(in crate::modules::transfer_confirmations) struct NewProofRepoInput {
    pub id: Uuid,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub storage_key: String,
    pub uploaded_by_id: Uuid,
}

pub(in crate::modules::transfer_confirmations) struct NewConfirmationItemRepoInput {
    pub id: Uuid,
    pub bill_id: Uuid,
    pub bill_item_id: Uuid,
    pub amount: i64,
}

pub(in crate::modules::transfer_confirmations) struct CreateConfirmationRepoInput {
    pub id: Uuid,
    pub confirmation_number: String,
    pub payer_user_id: Uuid,
    pub target_cash_account_id: Uuid,
    pub transfer_date: Date,
    pub amount: i64,
    pub note: Option<String>,
    pub proof_file: NewProofRepoInput,
    pub items: Vec<NewConfirmationItemRepoInput>,
}

#[derive(FromRow)]
pub(super) struct ConfirmationJoinRow {
    pub id: Uuid,
    pub confirmation_number: String,
    pub payer_user_id: Uuid,
    pub target_cash_account_id: Uuid,
    pub target_cash_account_name: String,
    pub target_bank_name: Option<String>,
    pub target_account_number: Option<String>,
    pub transfer_date: jiff_sqlx::Date,
    pub amount: i64,
    pub proof_file_id: Uuid,
    pub proof_original_name: String,
    pub proof_mime_type: String,
    pub proof_size_bytes: i32,
    pub proof_storage_key: String,
    pub proof_uploaded_by_id: Uuid,
    pub proof_created_at: jiff_sqlx::Timestamp,
    pub note: Option<String>,
    pub status: String,
    pub rejection_reason: Option<String>,
    pub reviewed_by_id: Option<Uuid>,
    pub reviewed_at: Option<jiff_sqlx::Timestamp>,
    pub student_payment_id: Option<Uuid>,
    pub student_payment_receipt_number: Option<String>,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
pub(super) struct ConfirmationItemJoinRow {
    pub id: Uuid,
    pub confirmation_id: Uuid,
    pub bill_id: Uuid,
    pub bill_number: String,
    pub payer_kind: String,
    pub payer_name_snapshot: String,
    pub payer_code_snapshot: String,
    pub bill_item_id: Uuid,
    pub bill_item_description: String,
    pub amount: i64,
    pub created_at: jiff_sqlx::Timestamp,
}

pub(super) struct PayerMeta {
    pub kind: Option<PayerKind>,
    pub name: String,
    pub code: String,
}

impl ConfirmationJoinRow {
    pub(super) fn into_row(
        self,
        payer: Option<PayerMeta>,
        items: Vec<TransferConfirmationItemRow>,
    ) -> Result<TransferConfirmationRow, AppError> {
        let status: TransferConfirmationStatus = self
            .status
            .parse()
            .map_err(|err| AppError::internal(format!("invalid confirmation status: {err}")))?;
        let (payer_kind, payer_name, payer_code) = match payer {
            Some(meta) => (meta.kind, meta.name, meta.code),
            None => (None, String::new(), String::new()),
        };
        Ok(TransferConfirmationRow {
            id: self.id,
            confirmation_number: self.confirmation_number,
            payer_user_id: self.payer_user_id,
            payer_kind,
            payer_name,
            payer_code,
            target_cash_account_id: self.target_cash_account_id,
            target_cash_account_name: self.target_cash_account_name,
            target_bank_name: self.target_bank_name,
            target_account_number: self.target_account_number,
            transfer_date: self.transfer_date.to_jiff(),
            amount: self.amount,
            proof_file_id: self.proof_file_id,
            proof_file: TransferConfirmationProofFileRow {
                id: self.proof_file_id,
                original_name: self.proof_original_name,
                mime_type: self.proof_mime_type,
                size_bytes: self.proof_size_bytes,
                storage_key: self.proof_storage_key,
                uploaded_by_id: self.proof_uploaded_by_id,
                created_at: self.proof_created_at.to_jiff(),
            },
            note: self.note,
            status,
            rejection_reason: self.rejection_reason,
            reviewed_by_id: self.reviewed_by_id,
            reviewed_at: self.reviewed_at.map(jiff_sqlx::Timestamp::to_jiff),
            student_payment_id: self.student_payment_id,
            student_payment_receipt_number: self.student_payment_receipt_number,
            created_at: self.created_at.to_jiff(),
            updated_at: self.updated_at.to_jiff(),
            items,
        })
    }
}
