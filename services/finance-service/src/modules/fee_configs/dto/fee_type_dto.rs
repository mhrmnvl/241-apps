use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::fee_configs::domain::FeeTypeRow;
use crate::shared::enums::BillingCycle;

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct ListFeeTypesQuery {
    pub is_active: Option<bool>,
    pub fund_id: Option<Uuid>,
    pub billing_cycle: Option<BillingCycle>,
    pub search: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateFeeTypeRequest {
    pub code: String,
    pub name: String,
    pub fund_id: Uuid,
    pub category_id: Uuid,
    pub receivable_coa_id: Uuid,
    pub revenue_coa_id: Uuid,
    pub billing_cycle: BillingCycle,
    pub default_amount: i64,
    #[serde(default)]
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateFeeTypeRequest {
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub fund_id: Option<Uuid>,
    #[serde(default)]
    pub category_id: Option<Uuid>,
    #[serde(default)]
    pub receivable_coa_id: Option<Uuid>,
    #[serde(default)]
    pub revenue_coa_id: Option<Uuid>,
    #[serde(default)]
    pub billing_cycle: Option<BillingCycle>,
    #[serde(default)]
    pub default_amount: Option<i64>,
    #[serde(default)]
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FeeTypeDto {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub fund_id: Uuid,
    pub category_id: Uuid,
    pub receivable_coa_id: Uuid,
    pub revenue_coa_id: Uuid,
    pub billing_cycle: BillingCycle,
    pub default_amount: i64,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<FeeTypeRow> for FeeTypeDto {
    fn from(row: FeeTypeRow) -> Self {
        Self {
            id: row.id,
            code: row.code,
            name: row.name,
            fund_id: row.fund_id,
            category_id: row.category_id,
            receivable_coa_id: row.receivable_coa_id,
            revenue_coa_id: row.revenue_coa_id,
            billing_cycle: row.billing_cycle,
            default_amount: row.default_amount,
            is_active: row.is_active,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}
