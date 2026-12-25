use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::actor_names;
use platform_core::pagination::SortOrder;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::domain::{CashTransferRecord, FundTransferRecord};
use crate::shared::enums::TransferStatus;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub enum TransferSortBy {
    #[default]
    TransferDate,
    DocumentNumber,
    Amount,
    CreatedAt,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct ListTransfersQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub sort_by: Option<TransferSortBy>,
    pub sort_order: Option<SortOrder>,
    pub from_date: Option<Date>,
    pub to_date: Option<Date>,
    pub status: Option<TransferStatus>,
    pub cash_account_id: Option<Uuid>,
    pub fund_id: Option<Uuid>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateCashTransferRequest {
    pub transfer_date: Date,
    pub from_cash_account_id: Uuid,
    pub to_cash_account_id: Uuid,
    pub fund_id: Uuid,
    pub amount: i64,
    pub description: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateFundTransferRequest {
    pub transfer_date: Date,
    pub cash_account_id: Uuid,
    pub from_fund_id: Uuid,
    pub to_fund_id: Uuid,
    pub amount: i64,
    pub description: String,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct VoidTransferRequest {
    pub void_reason: String,
    #[serde(default)]
    pub reversal_date: Option<Date>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CashTransferDto {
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
    pub created_by_name: Option<String>,
    pub void_reason: Option<String>,
    pub voided_by_id: Option<Uuid>,
    pub voided_by_name: Option<String>,
    pub voided_at: Option<Timestamp>,
    pub journal_entry_id: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FundTransferDto {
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
    pub created_by_name: Option<String>,
    pub void_reason: Option<String>,
    pub voided_by_id: Option<Uuid>,
    pub voided_by_name: Option<String>,
    pub voided_at: Option<Timestamp>,
    pub journal_entry_id: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

actor_names!(CashTransferDto { created_by_id => created_by_name, voided_by_id => voided_by_name });
actor_names!(FundTransferDto { created_by_id => created_by_name, voided_by_id => voided_by_name });

impl From<CashTransferRecord> for CashTransferDto {
    fn from(r: CashTransferRecord) -> Self {
        Self {
            id: r.id,
            document_number: r.document_number,
            transfer_date: r.transfer_date,
            from_cash_account_id: r.from_cash_account_id,
            to_cash_account_id: r.to_cash_account_id,
            fund_id: r.fund_id,
            amount: r.amount,
            description: r.description,
            status: r.status,
            created_by_id: r.created_by_id,
            created_by_name: None,
            void_reason: r.void_reason,
            voided_by_id: r.voided_by_id,
            voided_by_name: None,
            voided_at: r.voided_at,
            journal_entry_id: r.journal_entry_id,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

impl From<FundTransferRecord> for FundTransferDto {
    fn from(r: FundTransferRecord) -> Self {
        Self {
            id: r.id,
            document_number: r.document_number,
            transfer_date: r.transfer_date,
            cash_account_id: r.cash_account_id,
            from_fund_id: r.from_fund_id,
            to_fund_id: r.to_fund_id,
            amount: r.amount,
            description: r.description,
            status: r.status,
            created_by_id: r.created_by_id,
            created_by_name: None,
            void_reason: r.void_reason,
            voided_by_id: r.voided_by_id,
            voided_by_name: None,
            voided_at: r.voided_at,
            journal_entry_id: r.journal_entry_id,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}
