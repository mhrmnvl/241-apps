use chrono::{Datelike, NaiveDate};
use platform_core::error::AppError;
use uuid::Uuid;

use super::directory::{DashboardDirectory, load_directory_fail_soft, resolve_academic_year_id};
use crate::modules::bills::{ReceivablesSummary, get_receivables_summary};
use crate::modules::budgets::{ActiveBudgetSummary, get_active_budget_summary};
use crate::modules::dashboard::domain::{
    DashboardBillItemRecapRow, DashboardCashAccountItem, DashboardDailyReceiptSources,
    DashboardFundItem, DashboardOpenPayerReceivableRow, DashboardSummary, MonthSlot,
    MonthlyFlowRawRow, build_activity_recaps_by_class, build_month_window, build_monthly_series,
    build_year_month_window, compute_daily_receipts, month_slot_to_range,
    split_active_and_alumni_receivables, validate_dashboard_input,
};
use crate::modules::dashboard::dto::DashboardQuery;
use crate::modules::dashboard::repo::{self, CashAccountMetaRow, FundMetaRow, flows, receivables};
use crate::modules::ledger::{BalancesSnapshot, read_balances_snapshot};
use crate::modules::savings::sum_total_liability;
use crate::shared::date::today_jakarta;
use crate::state::FinanceState;

const DEFAULT_MONTHS: i32 = 12;

struct DashboardDbBundle {
    cash_account_rows: Vec<CashAccountMetaRow>,
    fund_rows: Vec<FundMetaRow>,
    pending_approval_count: i64,
    flow_rows: Vec<MonthlyFlowRawRow>,
    recv_summary: ReceivablesSummary,
    total_savings_liability: i64,
    budget_summary: ActiveBudgetSummary,
    daily_receipt_sources: DashboardDailyReceiptSources,
    open_receivable_rows: Vec<DashboardOpenPayerReceivableRow>,
    bill_item_recap_rows: Vec<DashboardBillItemRecapRow>,
}

pub(in crate::modules::dashboard) async fn execute(
    state: &FinanceState,
    query: DashboardQuery,
) -> Result<DashboardSummary, AppError> {
    let input = validate_dashboard_input(
        query.year,
        query.months,
        query.date,
        query.academic_year_id.as_deref(),
    )?;
    let today_wib = today_jakarta(state.tz);
    let target_daily_date = input.date.unwrap_or(today_wib);
    let slots = match input.year {
        Some(year) => build_year_month_window(year),
        None => build_month_window(
            today_wib.year(),
            today_wib.month(),
            input.months.unwrap_or(DEFAULT_MONTHS),
        ),
    };
    let (from_date, to_exclusive_date) = month_slot_to_range(&slots)?;
    let resolved_ay = resolve_academic_year_id(state, &input.academic_year_scope).await;

    let (bundle_res, directory) = tokio::join!(
        fetch_db_bundle(
            state,
            today_wib,
            target_daily_date,
            from_date,
            to_exclusive_date,
            resolved_ay,
        ),
        load_directory_fail_soft(state, resolved_ay),
    );
    let bundle = bundle_res?;
    let cash_ids: Vec<Uuid> = bundle.cash_account_rows.iter().map(|c| c.id).collect();
    let fund_ids: Vec<Uuid> = bundle.fund_rows.iter().map(|f| f.id).collect();
    let snapshot = read_balances_snapshot(&state.pool, &cash_ids, &fund_ids).await?;

    Ok(assemble_summary(
        bundle,
        &snapshot,
        &directory,
        target_daily_date,
        resolved_ay,
        &slots,
    ))
}

async fn fetch_db_bundle(
    state: &FinanceState,
    today_wib: NaiveDate,
    target_daily_date: NaiveDate,
    from_date: NaiveDate,
    to_exclusive_date: NaiveDate,
    resolved_ay: Option<Uuid>,
) -> Result<DashboardDbBundle, AppError> {
    let (
        cash_account_rows,
        fund_rows,
        pending_approval_count,
        flow_rows,
        recv_summary,
        total_savings_liability,
        budget_summary,
        daily_receipt_sources,
        open_receivable_rows,
        bill_item_recap_rows,
    ) = tokio::try_join!(
        repo::list_all_cash_accounts(&state.pool),
        repo::list_all_funds(&state.pool),
        repo::get_pending_approval_count(&state.pool),
        flows::get_monthly_cash_flows(&state.pool, from_date, to_exclusive_date),
        get_receivables_summary(&state.pool, today_wib),
        sum_total_liability(&state.pool),
        get_active_budget_summary(&state.pool, today_wib),
        flows::get_daily_receipt_sources(&state.pool, target_daily_date),
        receivables::get_open_receivables_by_payer(&state.pool),
        receivables::get_bill_item_recap_rows(&state.pool, resolved_ay),
    )?;
    Ok(DashboardDbBundle {
        cash_account_rows,
        fund_rows,
        pending_approval_count,
        flow_rows,
        recv_summary,
        total_savings_liability,
        budget_summary,
        daily_receipt_sources,
        open_receivable_rows,
        bill_item_recap_rows,
    })
}

fn assemble_summary(
    bundle: DashboardDbBundle,
    snapshot: &BalancesSnapshot,
    directory: &DashboardDirectory,
    target_daily_date: NaiveDate,
    resolved_academic_year_id: Option<Uuid>,
    slots: &[MonthSlot],
) -> DashboardSummary {
    let cash_accounts = map_cash_accounts(bundle.cash_account_rows, snapshot);
    let funds = map_funds(bundle.fund_rows, snapshot);
    let total_cash_balance = cash_accounts
        .iter()
        .fold(0_i64, |a, c| a.saturating_add(c.balance));
    let total_fund_cash_balance = funds
        .iter()
        .fold(0_i64, |a, f| a.saturating_add(f.cash_balance));
    let daily_receipts = compute_daily_receipts(target_daily_date, &bundle.daily_receipt_sources);
    let (active_student_receivables, alumni_receivables, alumni_receivable_count) =
        split_active_and_alumni_receivables(
            &bundle.open_receivable_rows,
            &directory.students_by_user_id,
            bundle.recv_summary.total_receivables,
        );
    let activity_recaps_by_class = build_activity_recaps_by_class(
        &bundle.bill_item_recap_rows,
        &directory.students_by_user_id,
        &directory.classroom_by_user_id,
    );
    DashboardSummary {
        total_cash_balance,
        total_fund_cash_balance,
        pending_approval_count: bundle.pending_approval_count,
        total_receivables: bundle.recv_summary.total_receivables,
        overdue_receivables: bundle.recv_summary.overdue_receivables,
        active_student_receivables,
        alumni_receivables,
        alumni_receivable_count,
        resolved_academic_year_id,
        total_savings_liability: bundle.total_savings_liability,
        active_budget_absorption_percent: bundle.budget_summary.active_budget_absorption_percent,
        over_budget_categories_count: bundle.budget_summary.over_budget_categories_count,
        daily_receipts,
        activity_recaps_by_class,
        cash_accounts,
        funds,
        monthly_series: build_monthly_series(slots, &bundle.flow_rows),
    }
}

fn map_cash_accounts(
    rows: Vec<CashAccountMetaRow>,
    snap: &BalancesSnapshot,
) -> Vec<DashboardCashAccountItem> {
    rows.into_iter()
        .map(|a| DashboardCashAccountItem {
            balance: snap.cash_account_balances.get(&a.id).copied().unwrap_or(0),
            id: a.id,
            code: a.code,
            name: a.name,
            account_type: a.account_type,
            is_default: a.is_default,
            is_active: a.is_active,
        })
        .collect()
}

fn map_funds(rows: Vec<FundMetaRow>, snap: &BalancesSnapshot) -> Vec<DashboardFundItem> {
    rows.into_iter()
        .map(|f| DashboardFundItem {
            cash_balance: snap.fund_cash_balances.get(&f.id).copied().unwrap_or(0),
            id: f.id,
            code: f.code,
            name: f.name,
            restriction: f.restriction,
            kind: f.kind,
            is_active: f.is_active,
        })
        .collect()
}
