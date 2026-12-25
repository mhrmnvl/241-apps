use std::cmp::Ordering;
use std::collections::HashMap;
use std::hash::BuildHasher;

use platform_core::error::AppError;
use uuid::Uuid;

use super::{PayrollRunQueueItem, PostedIntegrationJournalRef};
use crate::clients::payroll_runs::{PayrollRunKind, PayrollRunRef, PayrollRunStatus};

pub(crate) const PAYROLL_SOURCE_REF_PREFIX: &str = "PAYROLL_RUN:";

#[must_use]
pub(super) const fn payroll_kind_rank(kind: PayrollRunKind) -> u8 {
    match kind {
        PayrollRunKind::Original => 0,
        PayrollRunKind::Adjustment => 1,
    }
}

#[must_use]
pub(crate) const fn payroll_kind_label(kind: PayrollRunKind) -> &'static str {
    match kind {
        PayrollRunKind::Original => "ORIGINAL",
        PayrollRunKind::Adjustment => "ADJUSTMENT",
    }
}

#[must_use]
pub(crate) fn compare_payroll_run_order(
    a_kind: PayrollRunKind,
    a_sequence: i32,
    b_kind: PayrollRunKind,
    b_sequence: i32,
) -> Ordering {
    payroll_kind_rank(a_kind)
        .cmp(&payroll_kind_rank(b_kind))
        .then_with(|| a_sequence.cmp(&b_sequence))
}

#[must_use]
pub(crate) fn payroll_source_ref(run_id: Uuid) -> String {
    format!("{PAYROLL_SOURCE_REF_PREFIX}{run_id}")
}

#[must_use]
pub(crate) fn format_payroll_period_label(year: i32, month: i32) -> String {
    format!("{year:04}-{month:02}")
}

pub(crate) fn validate_payroll_year_filter(year: Option<i32>) -> Result<Option<i32>, AppError> {
    if let Some(value) = year
        && !(2000..=2100).contains(&value)
    {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "year")
            .with("min", 2000)
            .with("max", 2100));
    }
    Ok(year)
}

pub(crate) fn sum_i64_checked(values: impl IntoIterator<Item = i64>) -> Result<i64, AppError> {
    values.into_iter().try_fold(0i64, |acc, value| {
        acc.checked_add(value)
            .ok_or_else(|| AppError::bad_request("AMOUNT_TOO_LARGE"))
    })
}

pub(crate) fn build_payroll_run_queue<S: BuildHasher>(
    runs: &[PayrollRunRef],
    posted_by_source_ref: &HashMap<String, PostedIntegrationJournalRef, S>,
) -> Result<Vec<PayrollRunQueueItem>, AppError> {
    let mut by_period: HashMap<(i32, i32), Vec<&PayrollRunRef>> = HashMap::new();
    for run in runs {
        by_period
            .entry((run.year, run.month))
            .or_default()
            .push(run);
    }

    let mut items = Vec::with_capacity(runs.len());
    for period_runs in by_period.values() {
        append_period_queue_items(&mut items, period_runs, posted_by_source_ref)?;
    }

    items.sort_by(|a, b| {
        b.year
            .cmp(&a.year)
            .then_with(|| b.month.cmp(&a.month))
            .then_with(|| compare_payroll_run_order(b.kind, b.sequence, a.kind, a.sequence))
            .then_with(|| a.id.cmp(&b.id))
    });
    Ok(items)
}

fn append_period_queue_items<S: BuildHasher>(
    items: &mut Vec<PayrollRunQueueItem>,
    period_runs: &[&PayrollRunRef],
    posted_by_source_ref: &HashMap<String, PostedIntegrationJournalRef, S>,
) -> Result<(), AppError> {
    let highest_approved = period_runs
        .iter()
        .copied()
        .filter(|run| run.status == PayrollRunStatus::Approved)
        .max_by(|a, b| compare_payroll_run_order(a.kind, a.sequence, b.kind, b.sequence));
    let posted_net = sum_i64_checked(
        period_runs
            .iter()
            .filter_map(|run| posted_by_source_ref.get(&payroll_source_ref(run.id)))
            .map(|entry| entry.cash_net_outflow),
    )?;

    for &run in period_runs {
        let delta_net = run
            .totals
            .net
            .checked_sub(posted_net)
            .ok_or_else(|| AppError::bad_request("AMOUNT_TOO_LARGE"))?;
        let imported = posted_by_source_ref.get(&payroll_source_ref(run.id));
        let superseded = highest_approved.is_some_and(|best| {
            compare_payroll_run_order(best.kind, best.sequence, run.kind, run.sequence).is_gt()
        });
        items.push(PayrollRunQueueItem {
            id: run.id,
            year: run.year,
            month: run.month,
            kind: run.kind,
            sequence: run.sequence,
            status: run.status,
            note: run.note.clone(),
            approved_at: run.approved_at.clone(),
            created_at: run.created_at.clone(),
            totals: run.totals.clone(),
            posted_net,
            delta_net,
            superseded,
            imported_journal_id: imported.map(|entry| entry.id),
            imported_entry_number: imported.map(|entry| entry.entry_number.clone()),
        });
    }
    Ok(())
}
