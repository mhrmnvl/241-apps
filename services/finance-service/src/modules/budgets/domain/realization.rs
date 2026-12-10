use std::collections::{HashMap, HashSet};

use uuid::Uuid;

use super::{
    ActiveBudgetSummary, BudgetLineRecord, BudgetPlanRecord, BudgetRealizationLine,
    BudgetRealizationReport, BudgetRealizationTotals, CashRealizationAggregateRow,
};
use crate::shared::enums::CategoryDirection;
use crate::shared::money::ratio_percent_2dp;

#[must_use]
pub fn build_budget_realization_report(
    plan: BudgetPlanRecord,
    aggregates: &[CashRealizationAggregateRow],
) -> BudgetRealizationReport {
    let aggregate_map: HashMap<(Uuid, Uuid), &CashRealizationAggregateRow> = aggregates
        .iter()
        .map(|row| ((row.fund_id, row.category_id), row))
        .collect();

    let mut budgeted_keys = HashSet::with_capacity(plan.lines.len());
    let lines: Vec<BudgetRealizationLine> = plan
        .lines
        .iter()
        .map(|line| {
            let key = (line.fund_id, line.category_id);
            budgeted_keys.insert(key);
            build_budgeted_line(line, aggregate_map.get(&key).copied())
        })
        .collect();

    let mut unbudgeted_lines: Vec<BudgetRealizationLine> = aggregates
        .iter()
        .filter(|agg| !budgeted_keys.contains(&(agg.fund_id, agg.category_id)))
        .filter_map(build_unbudgeted_line)
        .collect();

    unbudgeted_lines.sort_by(|a, b| {
        a.direction
            .as_str()
            .cmp(b.direction.as_str())
            .then_with(|| a.fund_code.cmp(&b.fund_code))
            .then_with(|| a.category_code.cmp(&b.category_code))
    });

    let totals = compute_totals(&lines, &unbudgeted_lines);
    BudgetRealizationReport {
        plan,
        lines,
        unbudgeted_lines,
        totals,
    }
}

#[must_use]
pub fn summarize_active_budget_outflows(
    plan: BudgetPlanRecord,
    aggregates: &[CashRealizationAggregateRow],
) -> ActiveBudgetSummary {
    let plan_id = plan.id;
    let report = build_budget_realization_report(plan, aggregates);
    ActiveBudgetSummary {
        active_budget_plan_id: Some(plan_id),
        active_budget_absorption_percent: report.totals.outflow_absorption_percent,
        over_budget_categories_count: report.totals.over_budget_categories_count,
    }
}

fn build_budgeted_line(
    line: &BudgetLineRecord,
    agg: Option<&CashRealizationAggregateRow>,
) -> BudgetRealizationLine {
    let realized_amount = match (line.category_direction, agg) {
        (CategoryDirection::Inflow, Some(row)) => row.inflow_realized,
        (CategoryDirection::Outflow, Some(row)) => row.outflow_realized,
        (_, None) => 0,
    };
    let remaining_amount = line.planned_amount.saturating_sub(realized_amount);
    let is_over_budget = line.category_direction == CategoryDirection::Outflow
        && realized_amount > line.planned_amount;

    BudgetRealizationLine {
        line_id: Some(line.id),
        fund_id: line.fund_id,
        fund_code: line.fund_code.clone(),
        fund_name: line.fund_name.clone(),
        category_id: line.category_id,
        category_code: line.category_code.clone(),
        category_name: line.category_name.clone(),
        direction: line.category_direction,
        planned_amount: line.planned_amount,
        realized_amount,
        remaining_amount,
        absorption_percent: ratio_percent_2dp(realized_amount, line.planned_amount),
        is_over_budget,
        is_budgeted: true,
        note: line.note.clone(),
    }
}

fn build_unbudgeted_line(agg: &CashRealizationAggregateRow) -> Option<BudgetRealizationLine> {
    let realized_amount = match agg.category_direction {
        CategoryDirection::Inflow => agg.inflow_realized,
        CategoryDirection::Outflow => agg.outflow_realized,
    };
    if realized_amount == 0 {
        return None;
    }
    Some(BudgetRealizationLine {
        line_id: None,
        fund_id: agg.fund_id,
        fund_code: agg.fund_code.clone(),
        fund_name: agg.fund_name.clone(),
        category_id: agg.category_id,
        category_code: agg.category_code.clone(),
        category_name: agg.category_name.clone(),
        direction: agg.category_direction,
        planned_amount: 0,
        realized_amount,
        remaining_amount: realized_amount.saturating_neg(),
        absorption_percent: None,
        is_over_budget: false,
        is_budgeted: false,
        note: None,
    })
}

fn compute_totals(
    lines: &[BudgetRealizationLine],
    unbudgeted_lines: &[BudgetRealizationLine],
) -> BudgetRealizationTotals {
    let planned_inflow = sum_by(lines, CategoryDirection::Inflow, |l| l.planned_amount);
    let realized_inflow = sum_by(lines, CategoryDirection::Inflow, |l| l.realized_amount);
    let unbudgeted_inflow = sum_by(unbudgeted_lines, CategoryDirection::Inflow, |l| {
        l.realized_amount
    });
    let total_inflow_realized = realized_inflow.saturating_add(unbudgeted_inflow);

    let planned_outflow = sum_by(lines, CategoryDirection::Outflow, |l| l.planned_amount);
    let realized_outflow = sum_by(lines, CategoryDirection::Outflow, |l| l.realized_amount);
    let unbudgeted_outflow = sum_by(unbudgeted_lines, CategoryDirection::Outflow, |l| {
        l.realized_amount
    });
    let total_outflow_realized = realized_outflow.saturating_add(unbudgeted_outflow);

    let over_count = lines
        .iter()
        .filter(|l| l.direction == CategoryDirection::Outflow && l.is_over_budget)
        .count();

    BudgetRealizationTotals {
        planned_inflow,
        realized_inflow,
        unbudgeted_inflow,
        total_inflow_realized,
        inflow_realization_percent: ratio_percent_2dp(realized_inflow, planned_inflow),
        planned_outflow,
        realized_outflow,
        unbudgeted_outflow,
        total_outflow_realized,
        outflow_absorption_percent: ratio_percent_2dp(realized_outflow, planned_outflow),
        over_budget_categories_count: i64::try_from(over_count).unwrap_or(i64::MAX),
    }
}

fn sum_by(
    lines: &[BudgetRealizationLine],
    direction: CategoryDirection,
    selector: impl Fn(&BudgetRealizationLine) -> i64,
) -> i64 {
    lines
        .iter()
        .filter(|line| line.direction == direction)
        .fold(0_i64, |acc, line| acc.saturating_add(selector(line)))
}
