use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::bills::domain::{BillAdjustmentRow, BillItemRow, BillRow};
use crate::shared::enums::{BillAdjustmentKind, BillStatus, PayerKind};

pub(super) const BILL_COLS: &str = "sb.id, sb.bill_number, sb.payer_user_id, sb.payer_kind, \
    sb.payer_name_snapshot, sb.payer_code_snapshot, sb.admission_application_id, sb.student_id, \
    sb.academic_year_id, sb.semester_id, sb.period_year, sb.period_month, sb.issue_date, \
    sb.due_date, sb.is_opening_balance, sb.fee_package_id, sb.total_amount, sb.waived_amount, \
    sb.written_off_amount, sb.paid_amount, sb.status, sb.max_installment_semesters, sb.note, \
    sb.void_reason, sb.voided_by_id, sb.voided_at, sb.issue_journal_entry_id, sb.created_by_id, sb.created_at, sb.updated_at";

pub(super) const ITEM_COLS: &str = "id, bill_id, payer_user_id, fee_type_id, fund_id, \
    category_id, receivable_coa_id, revenue_coa_id, description, period_year, period_month, \
    amount, waived_amount, written_off_amount, paid_amount, is_voided, created_at, updated_at";

pub(super) const ADJ_COLS: &str = "id, bill_id, bill_item_id, kind, amount, reason, \
    approved_by_id, journal_entry_id, created_at";

#[derive(FromRow)]
pub(super) struct BillDbRow {
    pub id: Uuid,
    bill_number: String,
    payer_user_id: Uuid,
    payer_kind: String,
    payer_name_snapshot: String,
    payer_code_snapshot: String,
    admission_application_id: Option<Uuid>,
    student_id: Option<Uuid>,
    academic_year_id: Uuid,
    semester_id: Option<Uuid>,
    period_year: Option<i32>,
    period_month: Option<i32>,
    issue_date: jiff_sqlx::Date,
    due_date: Option<jiff_sqlx::Date>,
    is_opening_balance: bool,
    fee_package_id: Option<Uuid>,
    total_amount: i64,
    waived_amount: i64,
    written_off_amount: i64,
    paid_amount: i64,
    status: String,
    max_installment_semesters: Option<i32>,
    note: Option<String>,
    void_reason: Option<String>,
    voided_by_id: Option<Uuid>,
    voided_at: Option<jiff_sqlx::Timestamp>,
    issue_journal_entry_id: Option<Uuid>,
    created_by_id: Uuid,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
pub(super) struct BillItemDbRow {
    id: Uuid,
    bill_id: Uuid,
    payer_user_id: Uuid,
    fee_type_id: Uuid,
    fund_id: Uuid,
    category_id: Uuid,
    receivable_coa_id: Uuid,
    revenue_coa_id: Uuid,
    description: String,
    period_year: Option<i32>,
    period_month: Option<i32>,
    amount: i64,
    waived_amount: i64,
    written_off_amount: i64,
    paid_amount: i64,
    is_voided: bool,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
pub(super) struct BillAdjustmentDbRow {
    id: Uuid,
    bill_id: Uuid,
    bill_item_id: Uuid,
    kind: String,
    amount: i64,
    reason: String,
    approved_by_id: Uuid,
    journal_entry_id: Uuid,
    created_at: jiff_sqlx::Timestamp,
}

impl From<BillItemDbRow> for BillItemRow {
    fn from(row: BillItemDbRow) -> Self {
        Self {
            id: row.id,
            bill_id: row.bill_id,
            payer_user_id: row.payer_user_id,
            fee_type_id: row.fee_type_id,
            fund_id: row.fund_id,
            category_id: row.category_id,
            receivable_coa_id: row.receivable_coa_id,
            revenue_coa_id: row.revenue_coa_id,
            description: row.description,
            period_year: row.period_year,
            period_month: row.period_month,
            amount: row.amount,
            waived_amount: row.waived_amount,
            written_off_amount: row.written_off_amount,
            paid_amount: row.paid_amount,
            is_voided: row.is_voided,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        }
    }
}

impl TryFrom<BillAdjustmentDbRow> for BillAdjustmentRow {
    type Error = AppError;

    fn try_from(row: BillAdjustmentDbRow) -> Result<Self, Self::Error> {
        let kind: BillAdjustmentKind = row
            .kind
            .parse()
            .map_err(|err| AppError::internal(format!("invalid adjustment kind: {err}")))?;
        Ok(Self {
            id: row.id,
            bill_id: row.bill_id,
            bill_item_id: row.bill_item_id,
            kind,
            amount: row.amount,
            reason: row.reason,
            approved_by_id: row.approved_by_id,
            journal_entry_id: row.journal_entry_id,
            created_at: row.created_at.to_jiff(),
        })
    }
}

impl BillDbRow {
    pub(super) fn into_bill_row(
        self,
        items: Vec<BillItemRow>,
        adjustments: Vec<BillAdjustmentRow>,
    ) -> Result<BillRow, AppError> {
        let payer_kind: PayerKind = self
            .payer_kind
            .parse()
            .map_err(|err| AppError::internal(format!("invalid payer_kind: {err}")))?;
        let status: BillStatus = self
            .status
            .parse()
            .map_err(|err| AppError::internal(format!("invalid bill status: {err}")))?;
        Ok(BillRow {
            id: self.id,
            bill_number: self.bill_number,
            payer_user_id: self.payer_user_id,
            payer_kind,
            payer_name_snapshot: self.payer_name_snapshot,
            payer_code_snapshot: self.payer_code_snapshot,
            admission_application_id: self.admission_application_id,
            student_id: self.student_id,
            academic_year_id: self.academic_year_id,
            semester_id: self.semester_id,
            period_year: self.period_year,
            period_month: self.period_month,
            issue_date: self.issue_date.to_jiff(),
            due_date: self.due_date.map(jiff_sqlx::Date::to_jiff),
            is_opening_balance: self.is_opening_balance,
            fee_package_id: self.fee_package_id,
            total_amount: self.total_amount,
            waived_amount: self.waived_amount,
            written_off_amount: self.written_off_amount,
            paid_amount: self.paid_amount,
            status,
            max_installment_semesters: self.max_installment_semesters,
            note: self.note,
            void_reason: self.void_reason,
            voided_by_id: self.voided_by_id,
            voided_at: self.voided_at.map(jiff_sqlx::Timestamp::to_jiff),
            issue_journal_entry_id: self.issue_journal_entry_id,
            created_by_id: self.created_by_id,
            created_at: self.created_at.to_jiff(),
            updated_at: self.updated_at.to_jiff(),
            items,
            adjustments,
        })
    }
}
