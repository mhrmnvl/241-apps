use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::bills::{BillItemRow, BillRow};
use crate::shared::enums::{BillStatus, PayerKind};

#[derive(FromRow)]
pub(super) struct BillDbRow {
    pub id: Uuid,
    pub bill_number: String,
    pub payer_user_id: Uuid,
    pub payer_kind: String,
    pub payer_name_snapshot: String,
    pub payer_code_snapshot: String,
    pub admission_application_id: Option<Uuid>,
    pub student_id: Option<Uuid>,
    pub academic_year_id: Uuid,
    pub semester_id: Option<Uuid>,
    pub period_year: Option<i32>,
    pub period_month: Option<i32>,
    pub issue_date: jiff_sqlx::Date,
    pub due_date: Option<jiff_sqlx::Date>,
    pub is_opening_balance: bool,
    pub fee_package_id: Option<Uuid>,
    pub total_amount: i64,
    pub waived_amount: i64,
    pub written_off_amount: i64,
    pub paid_amount: i64,
    pub status: String,
    pub max_installment_semesters: Option<i32>,
    pub note: Option<String>,
    pub void_reason: Option<String>,
    pub voided_by_id: Option<Uuid>,
    pub voided_at: Option<jiff_sqlx::Timestamp>,
    pub issue_journal_entry_id: Option<Uuid>,
    pub created_by_id: Uuid,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
pub(super) struct BillItemDbRow {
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
    pub is_voided: bool,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

pub(super) fn map_item(row: BillItemDbRow) -> BillItemRow {
    BillItemRow {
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

pub(super) fn map_bill(row: BillDbRow, items: Vec<BillItemRow>) -> Result<BillRow, AppError> {
    let payer_kind: PayerKind = row
        .payer_kind
        .parse()
        .map_err(|err| AppError::internal(format!("invalid payer_kind: {err}")))?;
    let status: BillStatus = row
        .status
        .parse()
        .map_err(|err| AppError::internal(format!("invalid bill status: {err}")))?;
    Ok(BillRow {
        id: row.id,
        bill_number: row.bill_number,
        payer_user_id: row.payer_user_id,
        payer_kind,
        payer_name_snapshot: row.payer_name_snapshot,
        payer_code_snapshot: row.payer_code_snapshot,
        admission_application_id: row.admission_application_id,
        student_id: row.student_id,
        academic_year_id: row.academic_year_id,
        semester_id: row.semester_id,
        period_year: row.period_year,
        period_month: row.period_month,
        issue_date: row.issue_date.to_jiff(),
        due_date: row.due_date.map(jiff_sqlx::Date::to_jiff),
        is_opening_balance: row.is_opening_balance,
        fee_package_id: row.fee_package_id,
        total_amount: row.total_amount,
        waived_amount: row.waived_amount,
        written_off_amount: row.written_off_amount,
        paid_amount: row.paid_amount,
        status,
        max_installment_semesters: row.max_installment_semesters,
        note: row.note,
        void_reason: row.void_reason,
        voided_by_id: row.voided_by_id,
        voided_at: row.voided_at.map(jiff_sqlx::Timestamp::to_jiff),
        issue_journal_entry_id: row.issue_journal_entry_id,
        created_by_id: row.created_by_id,
        created_at: row.created_at.to_jiff(),
        updated_at: row.updated_at.to_jiff(),
        items,
        adjustments: Vec::new(),
    })
}
