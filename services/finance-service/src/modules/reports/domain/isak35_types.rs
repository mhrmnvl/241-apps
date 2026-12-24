use jiff::civil::Date;
use uuid::Uuid;

use crate::shared::enums::JournalSourceType;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct TriColumnAmount {
    pub unrestricted: i64,
    pub restricted: i64,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ActivityLineRow {
    pub account_id: Uuid,
    pub account_code: String,
    pub account_name: String,
    pub unrestricted: i64,
    pub restricted: i64,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ActivityReport {
    pub date_from: Date,
    pub date_to: Date,
    pub revenues: Vec<ActivityLineRow>,
    pub contra_revenues: Vec<ActivityLineRow>,
    pub expenses: Vec<ActivityLineRow>,
    pub total_revenue: TriColumnAmount,
    pub total_contra_revenue: TriColumnAmount,
    pub net_revenue: TriColumnAmount,
    pub total_expense: TriColumnAmount,
    pub surplus_deficit: TriColumnAmount,
    pub net_asset_reclassification: TriColumnAmount,
    pub net_asset_other_changes: TriColumnAmount,
    pub change_in_net_assets: TriColumnAmount,
    pub beginning_net_assets: TriColumnAmount,
    pub ending_net_assets: TriColumnAmount,
}

pub(crate) type BalanceSheetAccountRow = ActivityLineRow;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BalanceSheetTotals {
    pub assets: TriColumnAmount,
    pub liabilities: TriColumnAmount,
    pub net_assets: TriColumnAmount,
    pub liabilities_and_net_assets: TriColumnAmount,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BalanceSheetReport {
    pub as_of_date: Date,
    pub asset_items: Vec<BalanceSheetAccountRow>,
    pub liability_items: Vec<BalanceSheetAccountRow>,
    pub net_asset_items: Vec<BalanceSheetAccountRow>,
    pub accumulated_surplus: TriColumnAmount,
    pub totals: BalanceSheetTotals,
    pub is_balanced: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CashFlowItem {
    pub code: String,
    pub source_type: JournalSourceType,
    pub category_name: Option<String>,
    pub amount: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CashFlowReport {
    pub date_from: Date,
    pub date_to: Date,
    pub fund_id: Option<Uuid>,
    pub opening_cash: i64,
    pub operating_items: Vec<CashFlowItem>,
    pub investing_items: Vec<CashFlowItem>,
    pub financing_items: Vec<CashFlowItem>,
    pub adjustment_items: Vec<CashFlowItem>,
    pub net_operating: i64,
    pub net_investing: i64,
    pub net_financing: i64,
    pub net_adjustments: i64,
    pub net_cash_change: i64,
    pub ending_cash: i64,
    pub is_reconciled: bool,
}
