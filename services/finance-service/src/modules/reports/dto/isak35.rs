use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::reports::domain::{
    ActivityLineRow, ActivityReport, BalanceSheetReport, BalanceSheetTotals, TriColumnAmount,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TriColumnAmountDto {
    pub unrestricted: i64,
    pub restricted: i64,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Isak35AccountRowDto {
    pub account_id: Uuid,
    pub account_code: String,
    pub account_name: String,
    pub unrestricted: i64,
    pub restricted: i64,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ActivityReportResponseDto {
    pub from_date: Date,
    pub to_date: Date,
    pub revenues: Vec<Isak35AccountRowDto>,
    pub contra_revenues: Vec<Isak35AccountRowDto>,
    pub expenses: Vec<Isak35AccountRowDto>,
    pub total_revenue: TriColumnAmountDto,
    pub total_contra_revenue: TriColumnAmountDto,
    pub net_revenue: TriColumnAmountDto,
    pub total_expense: TriColumnAmountDto,
    pub surplus_deficit: TriColumnAmountDto,
    pub net_asset_reclassification: TriColumnAmountDto,
    pub net_asset_other_changes: TriColumnAmountDto,
    pub change_in_net_assets: TriColumnAmountDto,
    pub beginning_net_assets: TriColumnAmountDto,
    pub ending_net_assets: TriColumnAmountDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BalanceSheetTotalsDto {
    pub assets: TriColumnAmountDto,
    pub liabilities: TriColumnAmountDto,
    pub net_assets: TriColumnAmountDto,
    pub liabilities_and_net_assets: TriColumnAmountDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BalanceSheetReportResponseDto {
    pub as_of_date: Date,
    pub asset_items: Vec<Isak35AccountRowDto>,
    pub liability_items: Vec<Isak35AccountRowDto>,
    pub net_asset_items: Vec<Isak35AccountRowDto>,
    pub accumulated_surplus: TriColumnAmountDto,
    pub totals: BalanceSheetTotalsDto,
    pub is_balanced: bool,
}

impl From<TriColumnAmount> for TriColumnAmountDto {
    fn from(tri: TriColumnAmount) -> Self {
        Self {
            unrestricted: tri.unrestricted,
            restricted: tri.restricted,
            total: tri.total,
        }
    }
}

impl From<ActivityLineRow> for Isak35AccountRowDto {
    fn from(row: ActivityLineRow) -> Self {
        Self {
            account_id: row.account_id,
            account_code: row.account_code,
            account_name: row.account_name,
            unrestricted: row.unrestricted,
            restricted: row.restricted,
            total: row.total,
        }
    }
}

impl From<ActivityReport> for ActivityReportResponseDto {
    fn from(report: ActivityReport) -> Self {
        Self {
            from_date: report.from_date,
            to_date: report.to_date,
            revenues: report
                .revenues
                .into_iter()
                .map(Isak35AccountRowDto::from)
                .collect(),
            contra_revenues: report
                .contra_revenues
                .into_iter()
                .map(Isak35AccountRowDto::from)
                .collect(),
            expenses: report
                .expenses
                .into_iter()
                .map(Isak35AccountRowDto::from)
                .collect(),
            total_revenue: TriColumnAmountDto::from(report.total_revenue),
            total_contra_revenue: TriColumnAmountDto::from(report.total_contra_revenue),
            net_revenue: TriColumnAmountDto::from(report.net_revenue),
            total_expense: TriColumnAmountDto::from(report.total_expense),
            surplus_deficit: TriColumnAmountDto::from(report.surplus_deficit),
            net_asset_reclassification: TriColumnAmountDto::from(report.net_asset_reclassification),
            net_asset_other_changes: TriColumnAmountDto::from(report.net_asset_other_changes),
            change_in_net_assets: TriColumnAmountDto::from(report.change_in_net_assets),
            beginning_net_assets: TriColumnAmountDto::from(report.beginning_net_assets),
            ending_net_assets: TriColumnAmountDto::from(report.ending_net_assets),
        }
    }
}

impl From<BalanceSheetTotals> for BalanceSheetTotalsDto {
    fn from(totals: BalanceSheetTotals) -> Self {
        Self {
            assets: TriColumnAmountDto::from(totals.assets),
            liabilities: TriColumnAmountDto::from(totals.liabilities),
            net_assets: TriColumnAmountDto::from(totals.net_assets),
            liabilities_and_net_assets: TriColumnAmountDto::from(totals.liabilities_and_net_assets),
        }
    }
}

impl From<BalanceSheetReport> for BalanceSheetReportResponseDto {
    fn from(report: BalanceSheetReport) -> Self {
        Self {
            as_of_date: report.as_of_date,
            asset_items: report
                .asset_items
                .into_iter()
                .map(Isak35AccountRowDto::from)
                .collect(),
            liability_items: report
                .liability_items
                .into_iter()
                .map(Isak35AccountRowDto::from)
                .collect(),
            net_asset_items: report
                .net_asset_items
                .into_iter()
                .map(Isak35AccountRowDto::from)
                .collect(),
            accumulated_surplus: TriColumnAmountDto::from(report.accumulated_surplus),
            totals: BalanceSheetTotalsDto::from(report.totals),
            is_balanced: report.is_balanced,
        }
    }
}
