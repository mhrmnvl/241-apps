use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::actor_names;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::clients::identity_lookup::SchoolProfileRef;
use crate::modules::cashier_deposits::domain::{
    CashierDepositItemRow, CashierDepositRow, UnremittedCashReceiptRow,
};
use crate::shared::enums::{CashierDepositSourceType, CashierDepositStatus};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UnremittedCashReceiptDto {
    pub source_type: CashierDepositSourceType,
    pub source_id: Uuid,
    pub document_number: String,
    pub transaction_date: Date,
    pub description: Option<String>,
    pub counterparty_name: String,
    pub counterparty_code: String,
    pub cash_account_id: Uuid,
    pub cash_account_name: String,
    pub amount: i64,
    pub actor_id: Uuid,
    pub note: Option<String>,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CashierDepositItemDto {
    pub id: Uuid,
    pub source_type: CashierDepositSourceType,
    pub source_id: Uuid,
    pub document_number: String,
    pub transaction_date: Date,
    pub description: Option<String>,
    pub counterparty_name: String,
    pub counterparty_code: String,
    pub source_status: String,
    pub amount: i64,
    pub is_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CashierDepositDto {
    pub id: Uuid,
    pub deposit_number: String,
    pub deposit_date: Date,
    pub submitted_by_id: Uuid,
    pub submitted_by_name: Option<String>,
    pub submitted_at: Option<Timestamp>,
    pub received_by_id: Option<Uuid>,
    pub received_by_name: Option<String>,
    pub received_at: Option<Timestamp>,
    pub total_amount: i64,
    pub status: CashierDepositStatus,
    pub note: Option<String>,
    pub rejection_reason: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub items: Vec<CashierDepositItemDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CashierDepositDetailDto {
    pub school: SchoolProfileRef,
    pub deposit: CashierDepositDto,
}

actor_names!(CashierDepositDto { submitted_by_id => submitted_by_name, received_by_id => received_by_name });
actor_names!(CashierDepositDetailDto { ; deposit });

impl From<UnremittedCashReceiptRow> for UnremittedCashReceiptDto {
    fn from(row: UnremittedCashReceiptRow) -> Self {
        Self {
            source_type: row.source_type,
            source_id: row.source_id,
            document_number: row.document_number,
            transaction_date: row.transaction_date,
            description: row.description,
            counterparty_name: row.counterparty_name,
            counterparty_code: row.counterparty_code,
            cash_account_id: row.cash_account_id,
            cash_account_name: row.cash_account_name,
            amount: row.amount,
            actor_id: row.actor_id,
            note: row.note,
            created_at: row.created_at,
        }
    }
}

impl From<CashierDepositItemRow> for CashierDepositItemDto {
    fn from(row: CashierDepositItemRow) -> Self {
        Self {
            id: row.id,
            source_type: row.source_type,
            source_id: row.source_id,
            document_number: row.document_number,
            transaction_date: row.transaction_date,
            description: row.description,
            counterparty_name: row.counterparty_name,
            counterparty_code: row.counterparty_code,
            source_status: row.source_status,
            amount: row.amount,
            is_active: row.is_active,
        }
    }
}

impl From<CashierDepositRow> for CashierDepositDto {
    fn from(row: CashierDepositRow) -> Self {
        Self {
            id: row.id,
            deposit_number: row.deposit_number,
            deposit_date: row.deposit_date,
            submitted_by_id: row.submitted_by_id,
            submitted_by_name: None,
            submitted_at: row.submitted_at,
            received_by_id: row.received_by_id,
            received_by_name: None,
            received_at: row.received_at,
            total_amount: row.total_amount,
            status: row.status,
            note: row.note,
            rejection_reason: row.rejection_reason,
            created_at: row.created_at,
            updated_at: row.updated_at,
            items: row
                .items
                .into_iter()
                .map(CashierDepositItemDto::from)
                .collect(),
        }
    }
}
