use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::actor_names;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::savings::domain::SavingsTransactionRow;
use crate::shared::enums::{SavingsTxStatus, SavingsTxType};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentSavingsAccountDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub student_id: Option<Uuid>,
    pub student_nis: Option<String>,
    pub student_name: Option<String>,
    pub current_balance: i64,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentSavingsAccountListMetaDto {
    pub total: i64,
    pub page: i64,
    pub limit: i64,
    pub total_savings_liability: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentSavingsAccountListResponse {
    pub status_code: u16,
    pub message: String,
    pub data: Vec<StudentSavingsAccountDto>,
    pub meta: StudentSavingsAccountListMetaDto,
}

actor_names!(StudentSavingsTransactionDto { processed_by_id => processed_by_name, voided_by_id => voided_by_name });
actor_names!(StudentSavingsTransactionListResponse { ; data });

impl StudentSavingsAccountListResponse {
    pub fn ok(data: Vec<StudentSavingsAccountDto>, meta: StudentSavingsAccountListMetaDto) -> Self {
        Self {
            status_code: StatusCode::OK.as_u16(),
            message: "Success".to_owned(),
            data,
            meta,
        }
    }
}

impl IntoResponse for StudentSavingsAccountListResponse {
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(self)).into_response()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentSavingsTransactionDto {
    pub id: Uuid,
    pub slip_number: String,
    pub savings_account_id: Uuid,
    pub transaction_date: Date,
    #[serde(rename = "type")]
    pub tx_type: SavingsTxType,
    pub cash_account_id: Uuid,
    pub amount: i64,
    pub balance_after: i64,
    pub note: Option<String>,
    pub status: SavingsTxStatus,
    pub void_reason: Option<String>,
    pub voided_by_id: Option<Uuid>,
    pub voided_by_name: Option<String>,
    pub voided_at: Option<Timestamp>,
    pub processed_by_id: Uuid,
    pub processed_by_name: Option<String>,
    pub journal_entry_id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl From<SavingsTransactionRow> for StudentSavingsTransactionDto {
    fn from(tx: SavingsTransactionRow) -> Self {
        Self {
            id: tx.id,
            slip_number: tx.slip_number,
            savings_account_id: tx.savings_account_id,
            transaction_date: tx.transaction_date,
            tx_type: tx.tx_type,
            cash_account_id: tx.cash_account_id,
            amount: tx.amount,
            balance_after: tx.balance_after,
            note: tx.note,
            status: tx.status,
            void_reason: tx.void_reason,
            voided_by_id: tx.voided_by_id,
            voided_by_name: None,
            voided_at: tx.voided_at,
            processed_by_id: tx.processed_by_id,
            processed_by_name: None,
            journal_entry_id: tx.journal_entry_id,
            created_at: tx.created_at,
            updated_at: tx.updated_at,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentSavingsTransactionsMetaDto {
    pub total: i64,
    pub page: i64,
    pub limit: i64,
    pub account_id: Option<Uuid>,
    pub user_id: Uuid,
    pub student_id: Option<Uuid>,
    pub student_nis: Option<String>,
    pub student_name: Option<String>,
    pub current_balance: i64,
    pub is_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentSavingsTransactionListResponse {
    pub status_code: u16,
    pub message: String,
    pub data: Vec<StudentSavingsTransactionDto>,
    pub meta: StudentSavingsTransactionsMetaDto,
}

impl StudentSavingsTransactionListResponse {
    pub fn ok(
        data: Vec<StudentSavingsTransactionDto>,
        meta: StudentSavingsTransactionsMetaDto,
    ) -> Self {
        Self {
            status_code: StatusCode::OK.as_u16(),
            message: "Success".to_owned(),
            data,
            meta,
        }
    }
}

impl IntoResponse for StudentSavingsTransactionListResponse {
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(self)).into_response()
    }
}
