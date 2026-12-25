pub(super) mod bill_insert;
pub(super) mod reader;
mod rows;
pub(super) mod summary_reader;
pub(super) mod writer;

use jiff::civil::Date;
use platform_core::pagination::SortOrder;
use uuid::Uuid;

pub use reader::lock_bills_for_update_tx;
pub use summary_reader::{
    find_bills_by_ids, get_payer_receivables_summary, get_receivables_summary, list_bills_for_payer,
};
pub use writer::apply_paid_amounts_tx;

use crate::modules::bills::dto::BillSortBy;
use crate::shared::enums::{BillAdjustmentKind, BillStatus, PayerKind};

pub(in crate::modules::bills) struct ListBillsFilter {
    pub limit: i64,
    pub offset: i64,
    pub sort_by: BillSortBy,
    pub sort_order: SortOrder,
    pub payer_user_id: Option<Uuid>,
    pub payer_kind: Option<PayerKind>,
    pub fund_id: Option<Uuid>,
    pub academic_year_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub status: Option<BillStatus>,
    pub overdue_only: bool,
    pub today_wib: Date,
    pub is_opening_balance: Option<bool>,
    pub period_year: Option<i32>,
    pub period_month: Option<i32>,
    pub grade_payer_ids: Option<Vec<Uuid>>,
    pub search_pattern: Option<String>,
}

pub(in crate::modules::bills) struct CreateBillItemRepoInput {
    pub id: Uuid,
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
}

pub(in crate::modules::bills) struct CreateBillInitialAdjustmentRepoInput {
    pub id: Uuid,
    pub bill_item_id: Uuid,
    pub kind: BillAdjustmentKind,
    pub amount: i64,
    pub reason: String,
    pub approved_by_id: Uuid,
    pub journal_entry_id: Uuid,
}

pub(in crate::modules::bills) struct CreateBillRepoInput {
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
    pub status: BillStatus,
    pub max_installment_semesters: Option<i32>,
    pub note: Option<String>,
    pub issue_journal_entry_id: Uuid,
    pub created_by_id: Uuid,
    pub items: Vec<CreateBillItemRepoInput>,
    pub adjustments: Vec<CreateBillInitialAdjustmentRepoInput>,
}

pub(in crate::modules::bills) struct ApplyAdjustmentRepoInput {
    pub id: Uuid,
    pub bill_id: Uuid,
    pub bill_item_id: Uuid,
    pub kind: BillAdjustmentKind,
    pub amount: i64,
    pub reason: String,
    pub approved_by_id: Uuid,
    pub journal_entry_id: Uuid,
    pub new_bill_waived_amount: i64,
    pub new_bill_written_off_amount: i64,
    pub new_bill_status: BillStatus,
    pub new_item_waived_amount: i64,
    pub new_item_written_off_amount: i64,
}
