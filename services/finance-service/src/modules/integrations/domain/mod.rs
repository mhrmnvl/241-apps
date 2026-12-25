pub(crate) mod admission;
pub(crate) mod payroll;
mod payroll_lines;
mod payroll_queue;

use uuid::Uuid;

use crate::clients::admission_payments::{AdmissionPaymentBankAccountRef, AdmissionPaymentStatus};
use crate::clients::payroll_runs::{PayrollRunKind, PayrollRunStatus, PayrollRunTotalsRef};
use crate::modules::ledger::PostedJournal;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PostedIntegrationJournalRef {
    pub id: Uuid,
    pub entry_number: String,
    pub source_id: Option<Uuid>,
    pub source_ref: String,
    pub cash_net_outflow: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AdmissionPaymentQueueItem {
    pub payment_id: Uuid,
    pub application_id: Uuid,
    pub registration_number: String,
    pub applicant_name: String,
    pub wave_name: String,
    pub amount: i64,
    pub status: AdmissionPaymentStatus,
    pub transfer_date: Option<String>,
    pub verified_at: Option<String>,
    pub bank_account: Option<AdmissionPaymentBankAccountRef>,
    pub imported_journal_id: Option<Uuid>,
    pub imported_entry_number: Option<String>,
    pub status_mismatch: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PostAdmissionPaymentsResult {
    pub imported_count: usize,
    pub total_amount: i64,
    pub entries: Vec<PostedJournal>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PayrollRunQueueItem {
    pub id: Uuid,
    pub year: i32,
    pub month: i32,
    pub kind: PayrollRunKind,
    pub sequence: i32,
    pub status: PayrollRunStatus,
    pub note: Option<String>,
    pub approved_at: Option<String>,
    pub created_at: String,
    pub totals: PayrollRunTotalsRef,
    pub posted_net: i64,
    pub delta_net: i64,
    pub superseded: bool,
    pub imported_journal_id: Option<Uuid>,
    pub imported_entry_number: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PostPayrollRunResult {
    pub payroll_run_id: Uuid,
    pub year: i32,
    pub month: i32,
    pub kind: PayrollRunKind,
    pub sequence: i32,
    pub posted_net_before: i64,
    pub delta_net: i64,
    pub posted_net_after: i64,
    pub journal: PostedJournal,
}
