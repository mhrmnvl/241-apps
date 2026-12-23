use super::{
    DashboardCashAccountDto, DashboardClassActivityRecapDto, DashboardDailyReceiptsDto,
    DashboardFundDto, DashboardMonthlyPointDto, DashboardResponseDto,
};
use crate::modules::dashboard::domain::{
    DashboardCashAccountItem, DashboardClassActivityRecap, DashboardDailyReceipts,
    DashboardFundItem, DashboardMonthlyPoint, DashboardSummary,
};

impl From<DashboardCashAccountItem> for DashboardCashAccountDto {
    fn from(item: DashboardCashAccountItem) -> Self {
        Self {
            id: item.id,
            code: item.code,
            name: item.name,
            account_type: item.account_type,
            is_default: item.is_default,
            is_active: item.is_active,
            balance: item.balance,
        }
    }
}

impl From<DashboardFundItem> for DashboardFundDto {
    fn from(item: DashboardFundItem) -> Self {
        Self {
            id: item.id,
            code: item.code,
            name: item.name,
            restriction: item.restriction,
            kind: item.kind,
            is_active: item.is_active,
            cash_balance: item.cash_balance,
        }
    }
}

impl From<DashboardMonthlyPoint> for DashboardMonthlyPointDto {
    fn from(point: DashboardMonthlyPoint) -> Self {
        Self {
            month: point.month,
            year: point.year,
            month_number: point.month_number,
            inflow: point.inflow,
            outflow: point.outflow,
            net: point.net,
        }
    }
}

impl From<DashboardDailyReceipts> for DashboardDailyReceiptsDto {
    fn from(daily: DashboardDailyReceipts) -> Self {
        Self {
            date: daily.date,
            spp: daily.spp,
            ppdb: daily.ppdb,
            savings: daily.savings,
            other: daily.other,
            total: daily.total,
        }
    }
}

impl From<DashboardClassActivityRecap> for DashboardClassActivityRecapDto {
    fn from(item: DashboardClassActivityRecap) -> Self {
        Self {
            payer_group: item.payer_group,
            class_label: item.class_label,
            grade_level: item.grade_level,
            fee_type_id: item.fee_type_id,
            fee_type_code: item.fee_type_code,
            fee_type_name: item.fee_type_name,
            fund_code: item.fund_code,
            billed_amount: item.billed_amount,
            paid_amount: item.paid_amount,
            remaining_amount: item.remaining_amount,
            progress_percent: item.progress_percent,
            payer_count: item.payer_count,
        }
    }
}

impl From<DashboardSummary> for DashboardResponseDto {
    fn from(summary: DashboardSummary) -> Self {
        Self {
            total_cash_balance: summary.total_cash_balance,
            total_fund_cash_balance: summary.total_fund_cash_balance,
            pending_approval_count: summary.pending_approval_count,
            total_receivables: summary.total_receivables,
            overdue_receivables: summary.overdue_receivables,
            active_student_receivables: summary.active_student_receivables,
            alumni_receivables: summary.alumni_receivables,
            alumni_receivable_count: summary.alumni_receivable_count,
            resolved_academic_year_id: summary.resolved_academic_year_id,
            total_savings_liability: summary.total_savings_liability,
            active_budget_absorption_percent: summary.active_budget_absorption_percent,
            over_budget_categories_count: summary.over_budget_categories_count,
            daily_receipts: DashboardDailyReceiptsDto::from(summary.daily_receipts),
            activity_recaps_by_class: summary
                .activity_recaps_by_class
                .into_iter()
                .map(DashboardClassActivityRecapDto::from)
                .collect(),
            cash_accounts: summary
                .cash_accounts
                .into_iter()
                .map(DashboardCashAccountDto::from)
                .collect(),
            funds: summary
                .funds
                .into_iter()
                .map(DashboardFundDto::from)
                .collect(),
            monthly_series: summary
                .monthly_series
                .into_iter()
                .map(DashboardMonthlyPointDto::from)
                .collect(),
        }
    }
}
