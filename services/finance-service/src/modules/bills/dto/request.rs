use jiff::civil::Date;
use platform_core::pagination::SortOrder;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::shared::enums::{BillAdjustmentKind, BillStatus, PayerKind};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub enum BillSortBy {
    #[default]
    IssueDate,
    DueDate,
    BillNumber,
    TotalAmount,
    CreatedAt,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct ListBillsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub sort_by: Option<BillSortBy>,
    pub sort_order: Option<SortOrder>,
    pub payer_user_id: Option<Uuid>,
    pub payer_kind: Option<PayerKind>,
    pub fund_id: Option<Uuid>,
    pub academic_year_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub status: Option<BillStatus>,
    pub overdue_only: Option<bool>,
    pub is_opening_balance: Option<bool>,
    pub period_year: Option<i32>,
    pub period_month: Option<i32>,
    pub grade_id: Option<Uuid>,
    pub search: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct IssueBillRequest {
    pub payer_kind: PayerKind,
    pub payer_user_id: Uuid,
    #[serde(default)]
    pub fee_type_id: Option<Uuid>,
    #[serde(default)]
    pub fee_package_id: Option<Uuid>,
    pub academic_year_id: Uuid,
    #[serde(default)]
    pub semester_id: Option<Uuid>,
    #[serde(default)]
    pub period_year: Option<i32>,
    #[serde(default)]
    pub period_month: Option<i32>,
    pub issue_date: Date,
    #[serde(default)]
    pub due_date: Option<Date>,
    #[serde(default)]
    pub is_opening_balance: bool,
    #[serde(default)]
    pub amount: Option<i64>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BulkSppRequest {
    pub fee_type_id: Uuid,
    pub academic_year_id: Uuid,
    #[serde(default)]
    pub semester_id: Option<Uuid>,
    pub period_year: i32,
    pub period_month: i32,
    #[serde(default)]
    pub issue_date: Option<Date>,
    #[serde(default)]
    pub due_date: Option<Date>,
    #[serde(default)]
    pub grade_id: Option<Uuid>,
    #[serde(default)]
    pub classroom_id: Option<Uuid>,
    #[serde(default)]
    pub user_ids: Option<Vec<Uuid>>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AdjustBillRequest {
    pub kind: BillAdjustmentKind,
    pub item_id: Uuid,
    pub amount: i64,
    pub reason: String,
    #[serde(default)]
    pub adjustment_date: Option<Date>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct VoidBillRequest {
    pub void_reason: String,
    #[serde(default)]
    pub reversal_date: Option<Date>,
}
