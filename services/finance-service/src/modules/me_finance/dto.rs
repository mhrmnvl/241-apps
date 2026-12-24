use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use jiff::civil::Date;
use platform_core::pagination::SortOrder;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::bills::dto::BillSortBy;
use crate::modules::payments::dto::{PaymentSortBy, StudentPaymentDto};
use crate::modules::savings::dto::{SavingsTxSortBy, StudentSavingsTransactionDto};
use crate::shared::enums::{BillStatus, PaymentStatus, SavingsTxStatus, SavingsTxType};

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MeBillsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub sort_by: Option<BillSortBy>,
    pub sort_order: Option<SortOrder>,
    pub status: Option<BillStatus>,
    pub overdue_only: Option<bool>,
    pub academic_year_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MePaymentsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub sort_by: Option<PaymentSortBy>,
    pub sort_order: Option<SortOrder>,
    pub date_from: Option<Date>,
    pub date_to: Option<Date>,
    pub status: Option<PaymentStatus>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MeSavingsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub sort_by: Option<SavingsTxSortBy>,
    pub sort_order: Option<SortOrder>,
    #[serde(rename = "type")]
    pub tx_type: Option<SavingsTxType>,
    pub status: Option<SavingsTxStatus>,
    pub date_from: Option<Date>,
    pub date_to: Option<Date>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MeFinanceSummaryDto {
    pub running_installment_remaining: i64,
    pub overdue_amount: i64,
    pub total_remaining: i64,
    pub unpaid_bill_count: i64,
    pub total_paid_amount: i64,
    pub payment_count: i64,
    pub recent_payments: Vec<StudentPaymentDto>,
    pub savings_account_id: Option<Uuid>,
    pub savings_balance: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MeSavingsMetaDto {
    pub total: i64,
    pub page: i64,
    pub limit: i64,
    pub account_id: Option<Uuid>,
    pub user_id: Uuid,
    pub current_balance: i64,
    pub is_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MeSavingsListResponse {
    pub status_code: u16,
    pub message: String,
    pub data: Vec<StudentSavingsTransactionDto>,
    pub meta: MeSavingsMetaDto,
}

impl MeSavingsListResponse {
    pub(crate) fn ok(data: Vec<StudentSavingsTransactionDto>, meta: MeSavingsMetaDto) -> Self {
        Self {
            status_code: StatusCode::OK.as_u16(),
            message: "Success".to_owned(),
            data,
            meta,
        }
    }
}

impl IntoResponse for MeSavingsListResponse {
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(self)).into_response()
    }
}
