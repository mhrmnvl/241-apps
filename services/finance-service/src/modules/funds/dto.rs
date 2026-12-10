use chrono::{DateTime, Utc};
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::domain::{CategoryRow, FundRow};
use crate::shared::enums::{CategoryDirection, CategoryScope, FundKind, FundRestriction};

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct ListFundsQuery {
    pub is_active: Option<bool>,
    pub kind: Option<FundKind>,
    pub restriction: Option<FundRestriction>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateFundRequest {
    pub code: String,
    pub name: String,
    pub restriction: FundRestriction,
    #[serde(default)]
    pub kind: Option<FundKind>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub sort_order: Option<i32>,
    #[serde(default)]
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateFundRequest {
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub restriction: Option<FundRestriction>,
    #[serde(default)]
    pub kind: Option<FundKind>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub description: PatchField<String>,
    #[serde(default)]
    pub sort_order: Option<i32>,
    #[serde(default)]
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SetFundStatusRequest {
    pub is_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FundDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub restriction: FundRestriction,
    pub kind: FundKind,
    pub description: Option<String>,
    pub is_system: bool,
    pub is_active: bool,
    pub sort_order: i32,
    pub cash_balance: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl FundDto {
    #[must_use]
    pub fn from_row(row: FundRow, cash_balance: i64) -> Self {
        Self {
            id: row.id,
            code: row.code,
            name: row.name,
            restriction: row.restriction,
            kind: row.kind,
            description: row.description,
            is_system: row.is_system,
            is_active: row.is_active,
            sort_order: row.sort_order,
            cash_balance,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct ListCategoriesQuery {
    pub direction: Option<CategoryDirection>,
    pub scope: Option<CategoryScope>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateCategoryRequest {
    pub code: String,
    pub name: String,
    pub direction: CategoryDirection,
    #[serde(default)]
    pub scope: Option<CategoryScope>,
    pub coa_account_id: Uuid,
    #[serde(default)]
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCategoryRequest {
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub direction: Option<CategoryDirection>,
    #[serde(default)]
    pub scope: Option<CategoryScope>,
    #[serde(default)]
    pub coa_account_id: Option<Uuid>,
    #[serde(default)]
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SetCategoryStatusRequest {
    pub is_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TransactionCategoryDto {
    pub id: Uuid,
    pub fund_id: Uuid,
    pub code: String,
    pub name: String,
    pub direction: CategoryDirection,
    pub scope: CategoryScope,
    pub coa_account_id: Uuid,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<CategoryRow> for TransactionCategoryDto {
    fn from(row: CategoryRow) -> Self {
        Self {
            id: row.id,
            fund_id: row.fund_id,
            code: row.code,
            name: row.name,
            direction: row.direction,
            scope: row.scope,
            coa_account_id: row.coa_account_id,
            is_active: row.is_active,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}
