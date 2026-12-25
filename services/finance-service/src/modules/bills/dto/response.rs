use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::actor_names;
use platform_core::time::{jakarta_tz, today_jakarta};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::bills::domain::{
    BillAdjustmentRow, BillItemRow, BillRow, bill_schedule_status, compute_bill_item_remaining,
    compute_bill_remaining,
};
use crate::shared::enums::{BillAdjustmentKind, BillScheduleStatus, BillStatus, PayerKind};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BillItemDto {
    pub id: Uuid,
    pub bill_id: Uuid,
    pub payer_user_id: Uuid,
    pub fee_type_id: Uuid,
    pub fund_id: Uuid,
    pub category_id: Uuid,
    pub receivable_coa_id: Uuid,
    pub revenue_coa_id: Uuid,
    pub description: String,
    pub period_year: Option<i32>,
    pub period_month: Option<i32>,
    pub amount: i64,
    pub waived_amount: i64,
    pub written_off_amount: i64,
    pub paid_amount: i64,
    pub remaining_amount: i64,
    pub is_voided: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BillAdjustmentDto {
    pub id: Uuid,
    pub bill_id: Uuid,
    pub bill_item_id: Uuid,
    pub kind: BillAdjustmentKind,
    pub amount: i64,
    pub reason: String,
    pub approved_by_id: Uuid,
    pub approved_by_name: Option<String>,
    pub journal_entry_id: Uuid,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentBillDto {
    pub id: Uuid,
    pub bill_number: String,
    pub payer_user_id: Uuid,
    pub payer_kind: PayerKind,
    pub payer_name_snapshot: String,
    pub payer_code_snapshot: String,
    pub admission_application_id: Option<Uuid>,
    pub student_id: Option<Uuid>,
    pub academic_year_id: Uuid,
    pub semester_id: Option<Uuid>,
    pub period_year: Option<i32>,
    pub period_month: Option<i32>,
    pub issue_date: Date,
    pub due_date: Option<Date>,
    pub is_opening_balance: bool,
    pub fee_package_id: Option<Uuid>,
    pub total_amount: i64,
    pub waived_amount: i64,
    pub written_off_amount: i64,
    pub paid_amount: i64,
    pub remaining_amount: i64,
    pub status: BillStatus,
    pub schedule_status: BillScheduleStatus,
    pub max_installment_semesters: Option<i32>,
    pub note: Option<String>,
    pub void_reason: Option<String>,
    pub voided_by_id: Option<Uuid>,
    pub voided_by_name: Option<String>,
    pub voided_at: Option<Timestamp>,
    pub issue_journal_entry_id: Option<Uuid>,
    pub created_by_id: Uuid,
    pub created_by_name: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub items: Vec<BillItemDto>,
    pub adjustments: Vec<BillAdjustmentDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BulkSppResponse {
    pub created_count: usize,
    pub skipped_count: usize,
    pub bills: Vec<StudentBillDto>,
}

actor_names!(BillAdjustmentDto { approved_by_id => approved_by_name });
actor_names!(StudentBillDto { created_by_id => created_by_name, voided_by_id => voided_by_name; adjustments });

impl From<BillItemRow> for BillItemDto {
    fn from(item: BillItemRow) -> Self {
        let remaining_amount = compute_bill_item_remaining(&item);
        Self {
            id: item.id,
            bill_id: item.bill_id,
            payer_user_id: item.payer_user_id,
            fee_type_id: item.fee_type_id,
            fund_id: item.fund_id,
            category_id: item.category_id,
            receivable_coa_id: item.receivable_coa_id,
            revenue_coa_id: item.revenue_coa_id,
            description: item.description,
            period_year: item.period_year,
            period_month: item.period_month,
            amount: item.amount,
            waived_amount: item.waived_amount,
            written_off_amount: item.written_off_amount,
            paid_amount: item.paid_amount,
            remaining_amount,
            is_voided: item.is_voided,
            created_at: item.created_at,
            updated_at: item.updated_at,
        }
    }
}

impl From<BillAdjustmentRow> for BillAdjustmentDto {
    fn from(adj: BillAdjustmentRow) -> Self {
        Self {
            id: adj.id,
            bill_id: adj.bill_id,
            bill_item_id: adj.bill_item_id,
            kind: adj.kind,
            amount: adj.amount,
            reason: adj.reason,
            approved_by_id: adj.approved_by_id,
            approved_by_name: None,
            journal_entry_id: adj.journal_entry_id,
            created_at: adj.created_at,
        }
    }
}

impl From<BillRow> for StudentBillDto {
    fn from(bill: BillRow) -> Self {
        let remaining_amount = compute_bill_remaining(&bill);
        Self {
            id: bill.id,
            bill_number: bill.bill_number,
            payer_user_id: bill.payer_user_id,
            payer_kind: bill.payer_kind,
            payer_name_snapshot: bill.payer_name_snapshot,
            payer_code_snapshot: bill.payer_code_snapshot,
            admission_application_id: bill.admission_application_id,
            student_id: bill.student_id,
            academic_year_id: bill.academic_year_id,
            semester_id: bill.semester_id,
            period_year: bill.period_year,
            period_month: bill.period_month,
            issue_date: bill.issue_date,
            due_date: bill.due_date,
            is_opening_balance: bill.is_opening_balance,
            fee_package_id: bill.fee_package_id,
            total_amount: bill.total_amount,
            waived_amount: bill.waived_amount,
            written_off_amount: bill.written_off_amount,
            paid_amount: bill.paid_amount,
            remaining_amount,
            status: bill.status,
            schedule_status: bill_schedule_status(
                remaining_amount,
                bill.due_date,
                today_jakarta(&jakarta_tz()),
            ),
            max_installment_semesters: bill.max_installment_semesters,
            note: bill.note,
            void_reason: bill.void_reason,
            voided_by_id: bill.voided_by_id,
            voided_by_name: None,
            voided_at: bill.voided_at,
            issue_journal_entry_id: bill.issue_journal_entry_id,
            created_by_id: bill.created_by_id,
            created_by_name: None,
            created_at: bill.created_at,
            updated_at: bill.updated_at,
            items: bill.items.into_iter().map(BillItemDto::from).collect(),
            adjustments: bill
                .adjustments
                .into_iter()
                .map(BillAdjustmentDto::from)
                .collect(),
        }
    }
}
