use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::domain::{
    AdmissionPaymentQueueItem, PayrollRunQueueItem, PostAdmissionPaymentsResult,
    PostPayrollRunResult,
};
use crate::clients::admission_payments::{AdmissionPaymentBankAccountRef, AdmissionPaymentStatus};
use crate::clients::payroll_runs::{PayrollRunKind, PayrollRunStatus, PayrollRunTotalsRef};
use crate::modules::journals::dto::JournalEntryDto;

#[derive(Debug, Clone, Copy, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListAdmissionPaymentsQuery {
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PostAdmissionPaymentsRequest {
    pub payment_ids: Vec<Uuid>,
    pub cash_account_id: Uuid,
    pub transaction_date: Date,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListPayrollRunsQuery {
    pub year: Option<i32>,
}

#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PostPayrollRunAllocationRequest {
    pub fund_id: Uuid,
    pub amount: i64,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PostPayrollRunRequest {
    pub payroll_run_id: Uuid,
    pub cash_account_id: Uuid,
    pub transaction_date: Date,
    pub allocations: Vec<PostPayrollRunAllocationRequest>,
    #[serde(default)]
    pub recovery_account_code: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AdmissionPaymentIntegrationItemDto {
    pub payment_id: Uuid,
    pub application_id: Uuid,
    pub registration_number: String,
    pub applicant_name: String,
    pub wave_name: String,
    pub amount: i64,
    pub status: AdmissionPaymentStatus,
    #[schema(format = DateTime)]
    pub transfer_date: Option<String>,
    pub verified_at: Option<String>,
    pub bank_account: Option<AdmissionPaymentBankAccountRef>,
    pub imported_journal_id: Option<Uuid>,
    pub imported_entry_number: Option<String>,
    pub status_mismatch: bool,
}

impl From<AdmissionPaymentQueueItem> for AdmissionPaymentIntegrationItemDto {
    fn from(item: AdmissionPaymentQueueItem) -> Self {
        Self {
            payment_id: item.payment_id,
            application_id: item.application_id,
            registration_number: item.registration_number,
            applicant_name: item.applicant_name,
            wave_name: item.wave_name,
            amount: item.amount,
            status: item.status,
            transfer_date: item.transfer_date,
            verified_at: item.verified_at,
            bank_account: item.bank_account,
            imported_journal_id: item.imported_journal_id,
            imported_entry_number: item.imported_entry_number,
            status_mismatch: item.status_mismatch,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PostAdmissionPaymentsResponseDto {
    pub imported_count: usize,
    pub total_amount: i64,
    pub entries: Vec<JournalEntryDto>,
}

impl From<PostAdmissionPaymentsResult> for PostAdmissionPaymentsResponseDto {
    fn from(result: PostAdmissionPaymentsResult) -> Self {
        Self {
            imported_count: result.imported_count,
            total_amount: result.total_amount,
            entries: result
                .entries
                .into_iter()
                .map(JournalEntryDto::from)
                .collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PayrollRunIntegrationItemDto {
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

impl From<PayrollRunQueueItem> for PayrollRunIntegrationItemDto {
    fn from(item: PayrollRunQueueItem) -> Self {
        Self {
            id: item.id,
            year: item.year,
            month: item.month,
            kind: item.kind,
            sequence: item.sequence,
            status: item.status,
            note: item.note,
            approved_at: item.approved_at,
            created_at: item.created_at,
            totals: item.totals,
            posted_net: item.posted_net,
            delta_net: item.delta_net,
            superseded: item.superseded,
            imported_journal_id: item.imported_journal_id,
            imported_entry_number: item.imported_entry_number,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PostPayrollRunResponseDto {
    pub payroll_run_id: Uuid,
    pub year: i32,
    pub month: i32,
    pub kind: PayrollRunKind,
    pub sequence: i32,
    pub posted_net_before: i64,
    pub delta_net: i64,
    pub posted_net_after: i64,
    pub journal: JournalEntryDto,
}

impl From<PostPayrollRunResult> for PostPayrollRunResponseDto {
    fn from(result: PostPayrollRunResult) -> Self {
        Self {
            payroll_run_id: result.payroll_run_id,
            year: result.year,
            month: result.month,
            kind: result.kind,
            sequence: result.sequence,
            posted_net_before: result.posted_net_before,
            delta_net: result.delta_net,
            posted_net_after: result.posted_net_after,
            journal: JournalEntryDto::from(result.journal),
        }
    }
}
