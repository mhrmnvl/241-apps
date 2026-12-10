pub mod journal_policy;
pub mod policy;

use chrono::{DateTime, NaiveDate, Utc};
use platform_core::error::AppError;
use uuid::Uuid;

pub use journal_policy::{
    BillAdjustmentJournalInput, BillIssueJournalInput, NetAssetAccountIds,
    build_bill_adjustment_journal_lines, build_bill_issue_journal_lines,
};
pub use policy::{
    assert_bill_adjustable, assert_bill_voidable, compute_bill_item_remaining,
    compute_bill_remaining, compute_bill_status, select_active_concession_for_date,
};

use crate::shared::enums::{BillAdjustmentKind, BillStatus, PayerKind};

pub const MAX_NOTE_LEN: usize = 1000;
pub const MAX_REASON_LEN: usize = 1000;
pub const MAX_VOID_REASON_LEN: usize = 500;
pub const MAX_SEARCH_LEN: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BillItemRow {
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
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BillAdjustmentRow {
    pub id: Uuid,
    pub bill_id: Uuid,
    pub bill_item_id: Uuid,
    pub kind: BillAdjustmentKind,
    pub amount: i64,
    pub reason: String,
    pub approved_by: Uuid,
    pub journal_entry_id: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BillRow {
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
    pub issue_date: NaiveDate,
    pub due_date: Option<NaiveDate>,
    pub is_opening_balance: bool,
    pub fee_package_id: Option<Uuid>,
    pub total_amount: i64,
    pub waived_amount: i64,
    pub written_off_amount: i64,
    pub paid_amount: i64,
    pub status: BillStatus,
    pub max_installment_semesters: Option<i32>,
    pub note: Option<String>,
    pub void_reason: Option<String>,
    pub issue_journal_entry_id: Option<Uuid>,
    pub created_by: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub items: Vec<BillItemRow>,
    pub adjustments: Vec<BillAdjustmentRow>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BillItemPaidUpdate {
    pub bill_item_id: Uuid,
    pub new_paid_amount: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BillPaidUpdate {
    pub bill_id: Uuid,
    pub new_paid_amount: i64,
    pub new_status: BillStatus,
    pub items: Vec<BillItemPaidUpdate>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReceivablesSummary {
    pub total_receivables: i64,
    pub overdue_receivables: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PayerReceivablesSummary {
    pub running_installment_remaining: i64,
    pub overdue_amount: i64,
    pub total_remaining: i64,
    pub unpaid_bill_count: i64,
}

#[derive(Debug, Clone)]
pub struct BillIssuanceItemDraft {
    pub fee_type_id: Uuid,
    pub fund_id: Uuid,
    pub category_id: Uuid,
    pub receivable_coa_id: Uuid,
    pub revenue_coa_id: Uuid,
    pub description: String,
    pub amount: i64,
}

pub fn validate_required_reason(
    raw: &str,
    label: &str,
    max_len: usize,
) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request(format!("{label} wajib diisi")));
    }
    if trimmed.chars().count() > max_len {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max_len} karakter"
        )));
    }
    Ok(trimmed.to_owned())
}

pub fn validate_optional_note(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > MAX_NOTE_LEN {
        return Err(AppError::bad_request(format!(
            "Catatan maksimal {MAX_NOTE_LEN} karakter"
        )));
    }
    Ok(Some(trimmed.to_owned()))
}

pub fn validate_optional_period(
    period_year: Option<i32>,
    period_month: Option<i32>,
) -> Result<(Option<i32>, Option<i32>), AppError> {
    if period_year.is_some() != period_month.is_some() {
        return Err(AppError::bad_request(
            "periodYear dan periodMonth harus diisi bersamaan",
        ));
    }
    if let (Some(y), Some(m)) = (period_year, period_month) {
        validate_required_period(y, m)?;
    }
    Ok((period_year, period_month))
}

pub fn validate_required_period(year: i32, month: i32) -> Result<(), AppError> {
    if !(2000..=2100).contains(&year) {
        return Err(AppError::bad_request(
            "periodYear harus antara 2000 dan 2100",
        ));
    }
    if !(1..=12).contains(&month) {
        return Err(AppError::bad_request("periodMonth harus antara 1 dan 12"));
    }
    Ok(())
}

pub fn normalize_search_pattern(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > MAX_SEARCH_LEN {
        return Err(AppError::bad_request(format!(
            "Kata kunci pencarian maksimal {MAX_SEARCH_LEN} karakter"
        )));
    }
    let mut escaped = String::with_capacity(trimmed.len() + 2);
    escaped.push('%');
    for ch in trimmed.chars() {
        if matches!(ch, '\\' | '%' | '_') {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    escaped.push('%');
    Ok(Some(escaped))
}

#[must_use]
pub fn truncate_chars(raw: &str, max_chars: usize) -> String {
    raw.chars().take(max_chars).collect()
}
