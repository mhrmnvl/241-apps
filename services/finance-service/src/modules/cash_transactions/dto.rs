use chrono::{DateTime, NaiveDate, Utc};
use platform_core::pagination::SortOrder;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::domain::{CashTransactionRecord, FinanceProofFileRecord};
use crate::shared::enums::{CashTransactionStatus, CategoryDirection};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub enum CashTransactionSortBy {
    #[default]
    TransactionDate,
    DocumentNumber,
    Amount,
    CreatedAt,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct ListCashTransactionsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub sort_by: Option<CashTransactionSortBy>,
    pub sort_order: Option<SortOrder>,
    pub from_date: Option<NaiveDate>,
    pub to_date: Option<NaiveDate>,
    pub direction: Option<CategoryDirection>,
    pub status: Option<CashTransactionStatus>,
    pub cash_account_id: Option<Uuid>,
    pub fund_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub search: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateCashTransactionRequest {
    pub direction: CategoryDirection,
    pub transaction_date: NaiveDate,
    pub cash_account_id: Uuid,
    pub fund_id: Uuid,
    pub category_id: Uuid,
    pub amount: i64,
    pub description: String,
    #[serde(default)]
    pub counterparty: Option<String>,
    #[serde(default)]
    pub submit_immediately: bool,
    #[serde(default)]
    pub approve_immediately: bool,
    #[serde(default)]
    pub confirm_over_budget: bool,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCashTransactionRequest {
    #[serde(default)]
    pub transaction_date: Option<NaiveDate>,
    #[serde(default)]
    pub cash_account_id: Option<Uuid>,
    #[serde(default)]
    pub fund_id: Option<Uuid>,
    #[serde(default)]
    pub category_id: Option<Uuid>,
    #[serde(default)]
    pub amount: Option<i64>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub counterparty: PatchField<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ApproveCashTransactionRequest {
    #[serde(default)]
    pub confirm_over_budget: bool,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RejectCashTransactionRequest {
    pub rejection_reason: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct VoidCashTransactionRequest {
    pub void_reason: String,
    #[serde(default)]
    pub reversal_date: Option<NaiveDate>,
}

#[derive(ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UploadProofForm {
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FinanceProofFileDto {
    pub id: Uuid,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub storage_key: String,
    pub uploaded_by: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CashTransactionDto {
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
    pub proof_file: Option<FinanceProofFileDto>,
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

impl From<FinanceProofFileRecord> for FinanceProofFileDto {
    fn from(file: FinanceProofFileRecord) -> Self {
        Self {
            id: file.id,
            original_name: file.original_name,
            mime_type: file.mime_type,
            size_bytes: file.size_bytes,
            storage_key: file.storage_key,
            uploaded_by: file.uploaded_by,
            created_at: file.created_at,
        }
    }
}

impl From<CashTransactionRecord> for CashTransactionDto {
    fn from(tx: CashTransactionRecord) -> Self {
        Self {
            id: tx.id,
            document_number: tx.document_number,
            direction: tx.direction,
            transaction_date: tx.transaction_date,
            cash_account_id: tx.cash_account_id,
            fund_id: tx.fund_id,
            category_id: tx.category_id,
            amount: tx.amount,
            description: tx.description,
            counterparty: tx.counterparty,
            proof_file_id: tx.proof_file_id,
            proof_file: tx.proof_file.map(FinanceProofFileDto::from),
            status: tx.status,
            budget_warning_confirmed: tx.budget_warning_confirmed,
            created_by: tx.created_by,
            submitted_at: tx.submitted_at,
            approved_by: tx.approved_by,
            approved_at: tx.approved_at,
            rejection_reason: tx.rejection_reason,
            void_reason: tx.void_reason,
            journal_entry_id: tx.journal_entry_id,
            created_at: tx.created_at,
            updated_at: tx.updated_at,
        }
    }
}
