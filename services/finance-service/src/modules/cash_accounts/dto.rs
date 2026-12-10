use chrono::{DateTime, Utc};
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::domain::CashAccountRow;
use crate::shared::enums::CashAccountType;

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct ListCashAccountsQuery {
    #[serde(rename = "type")]
    pub account_type: Option<CashAccountType>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateCashAccountRequest {
    pub code: String,
    pub name: String,
    #[serde(rename = "type")]
    pub account_type: CashAccountType,
    #[serde(default)]
    pub bank_name: Option<String>,
    #[serde(default)]
    pub account_number: Option<String>,
    #[serde(default)]
    pub account_holder: Option<String>,
    #[serde(default)]
    pub coa_account_id: Option<Uuid>,
    #[serde(default)]
    pub is_default: Option<bool>,
    #[serde(default)]
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCashAccountRequest {
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, rename = "type")]
    pub account_type: Option<CashAccountType>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub bank_name: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub account_number: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub account_holder: PatchField<String>,
    #[serde(default)]
    pub is_default: Option<bool>,
    #[serde(default)]
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SetCashAccountStatusRequest {
    pub is_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CashAccountDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    #[serde(rename = "type")]
    pub account_type: CashAccountType,
    pub bank_name: Option<String>,
    pub account_number: Option<String>,
    pub account_holder: Option<String>,
    pub coa_account_id: Uuid,
    pub is_default: bool,
    pub is_active: bool,
    pub balance: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl CashAccountDto {
    #[must_use]
    pub fn from_row(row: CashAccountRow, balance: i64) -> Self {
        Self {
            id: row.id,
            code: row.code,
            name: row.name,
            account_type: row.account_type,
            bank_name: row.bank_name,
            account_number: row.account_number,
            account_holder: row.account_holder,
            coa_account_id: row.coa_account_id,
            is_default: row.is_default,
            is_active: row.is_active,
            balance,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}
