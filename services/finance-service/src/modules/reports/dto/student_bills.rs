use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::bills::dto::StudentBillDto;
use crate::modules::payments::dto::StudentPaymentDto;
use crate::modules::reports::domain::{
    PayerDirectoryEntry, StudentBillsPaymentsSummary, StudentBillsReport,
    StudentBillsReportSummary, StudentLedgerBillItem,
};
use crate::shared::enums::PayerKind;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PayerDirectoryEntryDto {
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
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentBillsSummaryDto {
    pub total_billed: i64,
    pub total_waived: i64,
    pub total_written_off: i64,
    pub total_paid: i64,
    pub running_installment_remaining: i64,
    pub overdue_amount: i64,
    pub total_remaining: i64,
    pub bill_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentLedgerBillDto {
    pub bill: StudentBillDto,
    pub remaining_amount: i64,
    pub is_overdue: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentBillsPaymentsSummaryDto {
    pub total_posted_amount: i64,
    pub posted_count: usize,
    pub voided_count: usize,
    pub payments: Vec<StudentPaymentDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentBillsReportResponseDto {
    pub as_of_date: Date,
    pub payer_info: PayerDirectoryEntryDto,
    pub summary: StudentBillsSummaryDto,
    pub bills: Vec<StudentLedgerBillDto>,
    pub payments_summary: StudentBillsPaymentsSummaryDto,
}

impl From<PayerDirectoryEntry> for PayerDirectoryEntryDto {
    fn from(entry: PayerDirectoryEntry) -> Self {
        Self {
            user_id: entry.user_id,
            payer_kind: entry.payer_kind,
            name: entry.name,
            nis: entry.nis,
            registration_number: entry.registration_number,
            payer_code: entry.payer_code,
            grade_name: entry.grade_name,
            wave_name: entry.wave_name,
            student_id: entry.student_id,
            admission_application_id: entry.admission_application_id,
        }
    }
}

impl From<StudentBillsReportSummary> for StudentBillsSummaryDto {
    fn from(summary: StudentBillsReportSummary) -> Self {
        Self {
            total_billed: summary.total_billed,
            total_waived: summary.total_waived,
            total_written_off: summary.total_written_off,
            total_paid: summary.total_paid,
            running_installment_remaining: summary.running_installment_remaining,
            overdue_amount: summary.overdue_amount,
            total_remaining: summary.total_remaining,
            bill_count: summary.bill_count,
        }
    }
}

impl From<StudentLedgerBillItem> for StudentLedgerBillDto {
    fn from(item: StudentLedgerBillItem) -> Self {
        Self {
            bill: StudentBillDto::from(item.bill),
            remaining_amount: item.remaining_amount,
            is_overdue: item.is_overdue,
        }
    }
}

impl From<StudentBillsPaymentsSummary> for StudentBillsPaymentsSummaryDto {
    fn from(summary: StudentBillsPaymentsSummary) -> Self {
        Self {
            total_posted_amount: summary.total_posted_amount,
            posted_count: summary.posted_count,
            voided_count: summary.voided_count,
            payments: summary
                .payments
                .into_iter()
                .map(StudentPaymentDto::from)
                .collect(),
        }
    }
}

impl From<StudentBillsReport> for StudentBillsReportResponseDto {
    fn from(report: StudentBillsReport) -> Self {
        Self {
            as_of_date: report.as_of_date,
            payer_info: PayerDirectoryEntryDto::from(report.payer_info),
            summary: StudentBillsSummaryDto::from(report.summary),
            bills: report
                .bills
                .into_iter()
                .map(StudentLedgerBillDto::from)
                .collect(),
            payments_summary: StudentBillsPaymentsSummaryDto::from(report.payments_summary),
        }
    }
}
