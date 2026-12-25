use jiff::civil::Date;
use platform_core::pagination::SortOrder;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::shared::enums::{PaymentMethod, PaymentStatus};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub enum PaymentSortBy {
    #[default]
    PaymentDate,
    ReceiptNumber,
    TotalAmount,
    CreatedAt,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct ListPaymentsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub sort_by: Option<PaymentSortBy>,
    pub sort_order: Option<SortOrder>,
    pub payer_user_id: Option<Uuid>,
    pub from_date: Option<Date>,
    pub to_date: Option<Date>,
    pub cash_account_id: Option<Uuid>,
    pub status: Option<PaymentStatus>,
    pub grade_id: Option<Uuid>,
    pub search: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PaymentAllocationRequest {
    pub bill_id: Uuid,
    pub bill_item_id: Uuid,
    pub amount: i64,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreatePaymentRequest {
    pub payer_user_id: Uuid,
    pub payment_date: Date,
    pub cash_account_id: Uuid,
    pub payment_method: PaymentMethod,
    pub allocations: Vec<PaymentAllocationRequest>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct VoidPaymentRequest {
    pub void_reason: String,
    #[serde(default)]
    pub reversal_date: Option<Date>,
}

#[derive(ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UploadPaymentProofForm {
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
}
