use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::cashier_deposits::domain::CashierDepositSourceRef;
use crate::shared::enums::{CashierDepositSourceType, CashierDepositStatus};

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CashierDepositSourceItemRequest {
    pub source_type: CashierDepositSourceType,
    pub source_id: Uuid,
}

impl From<CashierDepositSourceItemRequest> for CashierDepositSourceRef {
    fn from(value: CashierDepositSourceItemRequest) -> Self {
        Self {
            source_type: value.source_type,
            source_id: value.source_id,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListUnremittedQuery {
    pub source_type: Option<CashierDepositSourceType>,
    pub received_by_id: Option<Uuid>,
    pub cash_account_id: Option<Uuid>,
    pub from_date: Option<Date>,
    pub to_date: Option<Date>,
    pub search: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListCashierDepositsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub status: Option<CashierDepositStatus>,
    pub submitted_by_id: Option<Uuid>,
    pub from_date: Option<Date>,
    pub to_date: Option<Date>,
    pub search: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateCashierDepositRequest {
    pub deposit_date: Date,
    pub items: Vec<CashierDepositSourceItemRequest>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateCashierDepositRequest {
    pub deposit_date: Date,
    pub items: Vec<CashierDepositSourceItemRequest>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RejectCashierDepositRequest {
    pub rejection_reason: String,
}
