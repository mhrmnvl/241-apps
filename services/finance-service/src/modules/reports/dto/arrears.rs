use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::clients::student_lookup::StudentStatusFilter;
use crate::modules::reports::domain::{ArrearsPayerItem, ArrearsReport, ArrearsReportTotals};
use crate::shared::enums::PayerKind;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArrearsPayerItemDto {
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArrearsReportTotalsDto {
    pub payer_count: usize,
    pub open_bill_count: usize,
    pub running_installment_remaining: i64,
    pub overdue_amount: i64,
    pub total_remaining: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArrearsReportResponseDto {
    pub as_of_date: Date,
    pub items: Vec<ArrearsPayerItemDto>,
    pub totals: ArrearsReportTotalsDto,
}

impl From<ArrearsPayerItem> for ArrearsPayerItemDto {
    fn from(item: ArrearsPayerItem) -> Self {
        Self {
            payer_user_id: item.payer_user_id,
            payer_kind: item.payer_kind,
            payer_name: item.payer_name,
            nis: item.nis,
            registration_number: item.registration_number,
            payer_code: item.payer_code,
            grade_name: item.grade_name,
            wave_name: item.wave_name,
            student_status: item.student_status,
            open_bill_count: item.open_bill_count,
            running_installment_remaining: item.running_installment_remaining,
            overdue_amount: item.overdue_amount,
            total_remaining: item.total_remaining,
        }
    }
}

impl From<ArrearsReportTotals> for ArrearsReportTotalsDto {
    fn from(totals: ArrearsReportTotals) -> Self {
        Self {
            payer_count: totals.payer_count,
            open_bill_count: totals.open_bill_count,
            running_installment_remaining: totals.running_installment_remaining,
            overdue_amount: totals.overdue_amount,
            total_remaining: totals.total_remaining,
        }
    }
}

impl From<ArrearsReport> for ArrearsReportResponseDto {
    fn from(report: ArrearsReport) -> Self {
        Self {
            as_of_date: report.as_of_date,
            items: report
                .items
                .into_iter()
                .map(ArrearsPayerItemDto::from)
                .collect(),
            totals: ArrearsReportTotalsDto::from(report.totals),
        }
    }
}
