use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::reports::domain::{
    SavingsCardReport, SavingsRecapItem, SavingsRecapReport, SavingsRecapTotals,
};
use crate::modules::savings::dto::StudentSavingsTransactionDto;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SavingsRecapItemDto {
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SavingsRecapTotalsDto {
    pub account_count: usize,
    pub total_deposits: i64,
    pub total_withdrawals: i64,
    pub total_savings_liability: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SavingsRecapReportResponseDto {
    pub as_of_date: Date,
    pub items: Vec<SavingsRecapItemDto>,
    pub totals: SavingsRecapTotalsDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SavingsCardReportResponseDto {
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
    pub transactions: Vec<StudentSavingsTransactionDto>,
}

impl From<SavingsRecapItem> for SavingsRecapItemDto {
    fn from(item: SavingsRecapItem) -> Self {
        Self {
            account_id: item.account_id,
            user_id: item.user_id,
            student_id: item.student_id,
            student_name: item.student_name,
            nis: item.nis,
            grade_name: item.grade_name,
            is_active: item.is_active,
            total_deposits: item.total_deposits,
            total_withdrawals: item.total_withdrawals,
            current_balance: item.current_balance,
        }
    }
}

impl From<SavingsRecapTotals> for SavingsRecapTotalsDto {
    fn from(totals: SavingsRecapTotals) -> Self {
        Self {
            account_count: totals.account_count,
            total_deposits: totals.total_deposits,
            total_withdrawals: totals.total_withdrawals,
            total_savings_liability: totals.total_savings_liability,
        }
    }
}

impl From<SavingsRecapReport> for SavingsRecapReportResponseDto {
    fn from(report: SavingsRecapReport) -> Self {
        Self {
            as_of_date: report.as_of_date,
            items: report
                .items
                .into_iter()
                .map(SavingsRecapItemDto::from)
                .collect(),
            totals: SavingsRecapTotalsDto::from(report.totals),
        }
    }
}

impl From<SavingsCardReport> for SavingsCardReportResponseDto {
    fn from(report: SavingsCardReport) -> Self {
        Self {
            as_of_date: report.as_of_date,
            account_id: report.account_id,
            user_id: report.user_id,
            student_id: report.student_id,
            student_name: report.student_name,
            nis: report.nis,
            grade_name: report.grade_name,
            is_active: report.is_active,
            total_deposits: report.total_deposits,
            total_withdrawals: report.total_withdrawals,
            current_balance: report.current_balance,
            transactions: report
                .transactions
                .into_iter()
                .map(StudentSavingsTransactionDto::from)
                .collect(),
        }
    }
}
