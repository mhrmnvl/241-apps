mod policy;
mod transitions;

use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

pub use policy::{normalize_deposit_items, validate_deposit_candidate_sources};
pub use transitions::{
    assert_editable_status, assert_receivable_status, assert_rejectable_status,
    assert_submittable_status, checked_sum_rupiah, normalize_search_pattern,
    validate_optional_note, validate_rejection_reason,
};

use crate::shared::enums::{
    CashAccountType, CashierDepositSourceType, CashierDepositStatus, CategoryDirection,
    PaymentMethod, SavingsTxType,
};

pub const MAX_NOTE_LEN: usize = 1000;
pub const MAX_REJECTION_REASON_LEN: usize = 500;
pub const MAX_SEARCH_LEN: usize = 100;
pub const FALLBACK_STUDENT_NAME: &str = "Santri";
pub const DEFAULT_SCHOOL_NAME: &str = "MTs Persis 241 Al-Ikhlash";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CashierDepositSourceRef {
    pub source_type: CashierDepositSourceType,
    pub source_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnremittedCashReceiptRow {
    pub source_type: CashierDepositSourceType,
    pub source_id: Uuid,
    pub document_number: String,
    pub transaction_date: NaiveDate,
    pub description: String,
    pub counterparty_user_id: Option<Uuid>,
    pub counterparty_name: String,
    pub counterparty_code: String,
    pub cash_account_id: Uuid,
    pub cash_account_name: String,
    pub amount: i64,
    pub actor_id: Uuid,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepositCandidateSourceRow {
    pub source_type: CashierDepositSourceType,
    pub source_id: Uuid,
    pub document_number: String,
    pub source_status: String,
    pub cash_account_type: CashAccountType,
    pub payment_method: Option<PaymentMethod>,
    pub savings_type: Option<SavingsTxType>,
    pub cash_direction: Option<CategoryDirection>,
    pub amount: i64,
    pub active_deposit_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CashierDepositItemRow {
    pub id: Uuid,
    pub deposit_id: Uuid,
    pub source_type: CashierDepositSourceType,
    pub source_id: Uuid,
    pub document_number: String,
    pub transaction_date: NaiveDate,
    pub description: String,
    pub counterparty_user_id: Option<Uuid>,
    pub counterparty_name: String,
    pub counterparty_code: String,
    pub source_status: String,
    pub amount: i64,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CashierDepositRow {
    pub id: Uuid,
    pub deposit_number: String,
    pub deposit_date: NaiveDate,
    pub submitted_by: Uuid,
    pub submitted_at: Option<DateTime<Utc>>,
    pub received_by: Option<Uuid>,
    pub received_at: Option<DateTime<Utc>>,
    pub total_amount: i64,
    pub status: CashierDepositStatus,
    pub note: Option<String>,
    pub rejection_reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub items: Vec<CashierDepositItemRow>,
}
