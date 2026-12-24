use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::reports::domain::{CashFlowItem, CashFlowReport};
use crate::shared::enums::JournalSourceType;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CashFlowItemDto {
    pub code: String,
    pub source_type: JournalSourceType,
    pub category_name: Option<String>,
    pub amount: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CashFlowReportResponseDto {
    pub date_from: Date,
    pub date_to: Date,
    pub fund_id: Option<Uuid>,
    pub opening_cash: i64,
    pub operating_items: Vec<CashFlowItemDto>,
    pub investing_items: Vec<CashFlowItemDto>,
    pub financing_items: Vec<CashFlowItemDto>,
    pub adjustment_items: Vec<CashFlowItemDto>,
    pub net_operating: i64,
    pub net_investing: i64,
    pub net_financing: i64,
    pub net_adjustments: i64,
    pub net_cash_change: i64,
    pub ending_cash: i64,
    pub is_reconciled: bool,
}

impl From<CashFlowItem> for CashFlowItemDto {
    fn from(item: CashFlowItem) -> Self {
        Self {
            code: item.code,
            source_type: item.source_type,
            category_name: item.category_name,
            amount: item.amount,
        }
    }
}

impl From<CashFlowReport> for CashFlowReportResponseDto {
    fn from(report: CashFlowReport) -> Self {
        Self {
            date_from: report.date_from,
            date_to: report.date_to,
            fund_id: report.fund_id,
            opening_cash: report.opening_cash,
            operating_items: report
                .operating_items
                .into_iter()
                .map(CashFlowItemDto::from)
                .collect(),
            investing_items: report
                .investing_items
                .into_iter()
                .map(CashFlowItemDto::from)
                .collect(),
            financing_items: report
                .financing_items
                .into_iter()
                .map(CashFlowItemDto::from)
                .collect(),
            adjustment_items: report
                .adjustment_items
                .into_iter()
                .map(CashFlowItemDto::from)
                .collect(),
            net_operating: report.net_operating,
            net_investing: report.net_investing,
            net_financing: report.net_financing,
            net_adjustments: report.net_adjustments,
            net_cash_change: report.net_cash_change,
            ending_cash: report.ending_cash,
            is_reconciled: report.is_reconciled,
        }
    }
}
