use chrono::NaiveDate;
use platform_core::pagination::SortOrder;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::shared::enums::{SavingsTxStatus, SavingsTxType};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub enum SavingsAccountSortBy {
    CurrentBalance,
    #[default]
    UpdatedAt,
    CreatedAt,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub enum SavingsTxSortBy {
    #[default]
    TransactionDate,
    SlipNumber,
    Amount,
    CreatedAt,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct ListSavingsAccountsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub sort_by: Option<SavingsAccountSortBy>,
    pub sort_order: Option<SortOrder>,
    pub search: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct ListSavingsTransactionsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub sort_by: Option<SavingsTxSortBy>,
    pub sort_order: Option<SortOrder>,
    #[serde(rename = "type")]
    pub tx_type: Option<SavingsTxType>,
    pub status: Option<SavingsTxStatus>,
    pub from_date: Option<NaiveDate>,
    pub to_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DepositSavingsRequest {
    pub user_id: Uuid,
    pub transaction_date: NaiveDate,
    pub cash_account_id: Uuid,
    pub amount: i64,
    #[serde(default)]
    pub is_opening_balance: bool,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct WithdrawSavingsRequest {
    pub user_id: Uuid,
    pub transaction_date: NaiveDate,
    pub cash_account_id: Uuid,
    pub amount: i64,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct VoidSavingsTransactionRequest {
    pub void_reason: String,
    #[serde(default)]
    pub reversal_date: Option<NaiveDate>,
}
