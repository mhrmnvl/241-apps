use jiff::Timestamp;
use jiff::civil::Date;
use uuid::Uuid;

use crate::clients::student_lookup::StudentStatusFilter;
use crate::modules::bills::BillRow;
use crate::modules::payments::PaymentRow;
use crate::modules::savings::SavingsTransactionRow;
use crate::shared::enums::PayerKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ResolvedStudent {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    pub status: Option<StudentStatusFilter>,
    pub grade_name: Option<String>,
    pub full_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PayerDirectoryEntry {
    pub user_id: Uuid,
    pub payer_kind: PayerKind,
    pub name: String,
    pub nis: Option<String>,
    pub registration_number: Option<String>,
    pub payer_code: String,
    pub grade_name: Option<String>,
    pub wave_name: Option<String>,
    pub student_id: Option<Uuid>,
    pub admission_application_id: Option<Uuid>,
    pub student_status: Option<StudentStatusFilter>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ArrearsPayerItem {
    pub payer_user_id: Uuid,
    pub payer_kind: PayerKind,
    pub payer_name: String,
    pub nis: Option<String>,
    pub registration_number: Option<String>,
    pub payer_code: String,
    pub grade_name: Option<String>,
    pub wave_name: Option<String>,
    pub student_status: Option<StudentStatusFilter>,
    pub open_bill_count: usize,
    pub running_installment_remaining: i64,
    pub overdue_amount: i64,
    pub total_remaining: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ArrearsReportTotals {
    pub payer_count: usize,
    pub open_bill_count: usize,
    pub running_installment_remaining: i64,
    pub overdue_amount: i64,
    pub total_remaining: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ArrearsReport {
    pub as_of_date: Date,
    pub items: Vec<ArrearsPayerItem>,
    pub totals: ArrearsReportTotals,
}

#[derive(Debug, Clone)]
pub(crate) struct StudentLedgerBillItem {
    pub bill: BillRow,
    pub remaining_amount: i64,
    pub is_overdue: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StudentBillsReportSummary {
    pub total_billed: i64,
    pub total_waived: i64,
    pub total_written_off: i64,
    pub total_paid: i64,
    pub running_installment_remaining: i64,
    pub overdue_amount: i64,
    pub total_remaining: i64,
    pub bill_count: usize,
}

#[derive(Debug, Clone)]
pub(crate) struct StudentBillsPaymentsSummary {
    pub total_posted_amount: i64,
    pub posted_count: usize,
    pub voided_count: usize,
    pub payments: Vec<PaymentRow>,
}

#[derive(Debug, Clone)]
pub(crate) struct StudentBillsReport {
    pub as_of_date: Date,
    pub payer_info: PayerDirectoryEntry,
    pub summary: StudentBillsReportSummary,
    pub bills: Vec<StudentLedgerBillItem>,
    pub payments_summary: StudentBillsPaymentsSummary,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SavingsAccountTotalsRecord {
    pub id: Uuid,
    pub user_id: Uuid,
    pub current_balance: i64,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub total_deposits: i64,
    pub total_withdrawals: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SavingsRecapItem {
    pub account_id: Uuid,
    pub user_id: Uuid,
    pub student_id: Option<Uuid>,
    pub student_name: Option<String>,
    pub nis: Option<String>,
    pub grade_name: Option<String>,
    pub is_active: bool,
    pub total_deposits: i64,
    pub total_withdrawals: i64,
    pub current_balance: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SavingsRecapTotals {
    pub account_count: usize,
    pub total_deposits: i64,
    pub total_withdrawals: i64,
    pub total_savings_liability: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SavingsRecapReport {
    pub as_of_date: Date,
    pub items: Vec<SavingsRecapItem>,
    pub totals: SavingsRecapTotals,
}

#[derive(Debug, Clone)]
pub(crate) struct SavingsCardReport {
    pub as_of_date: Date,
    pub account_id: Option<Uuid>,
    pub user_id: Uuid,
    pub student_id: Option<Uuid>,
    pub student_name: Option<String>,
    pub nis: Option<String>,
    pub grade_name: Option<String>,
    pub is_active: bool,
    pub total_deposits: i64,
    pub total_withdrawals: i64,
    pub current_balance: i64,
    pub transactions: Vec<SavingsTransactionRow>,
}
