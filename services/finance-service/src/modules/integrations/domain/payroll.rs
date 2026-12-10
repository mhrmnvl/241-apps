use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;

use platform_core::error::AppError;
use uuid::Uuid;

use super::PostedIntegrationJournalRef;
pub use super::payroll_lines::{
    MAX_RECOVERY_CODE_LEN, PAYROLL_EXPENSE_COA_CODE, PREFERRED_PAYROLL_CATEGORY_CODES,
    PayrollLineAllocation, build_payroll_import_journal_lines, build_payroll_journal_description,
    normalize_recovery_account_code, pick_payroll_category_id_for_fund,
    resolve_payroll_line_allocations, validate_payroll_contra_account,
};
pub use super::payroll_queue::{
    PAYROLL_SOURCE_REF_PREFIX, build_payroll_run_queue, compare_payroll_run_order,
    format_payroll_period_label, payroll_kind_label, payroll_source_ref, sum_i64_checked,
    validate_payroll_year_filter,
};
use crate::modules::cash_accounts::CashAccountRow;
use crate::modules::funds::FundRow;
use crate::platform::payroll_runs::{PayrollRunRef, PayrollRunStatus};
use crate::shared::enums::FundKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PayrollFundAllocationInput {
    pub fund_id: Uuid,
    pub amount: i64,
}

#[derive(Debug, Clone)]
pub struct ResolvedPayrollFundAllocation {
    pub fund: FundRow,
    pub amount: i64,
}

#[derive(Debug, Clone)]
pub struct ValidatedPayrollPost {
    pub posted_net_before: i64,
    pub delta_net: i64,
    pub cash_account: CashAccountRow,
    pub resolved_allocations: Vec<ResolvedPayrollFundAllocation>,
}

pub fn validate_payroll_allocation_inputs(
    allocations: &[PayrollFundAllocationInput],
) -> Result<(), AppError> {
    if allocations.is_empty() {
        return Err(AppError::bad_request_code(
            "INVALID_PAYROLL_ALLOCATION",
            "Minimal satu alokasi dana payroll wajib diisi",
        ));
    }
    let mut seen = HashSet::with_capacity(allocations.len());
    for alloc in allocations {
        if alloc.amount <= 0 {
            return Err(AppError::bad_request_code(
                "INVALID_PAYROLL_ALLOCATION",
                "Nominal alokasi dana payroll harus lebih besar dari nol",
            ));
        }
        if !seen.insert(alloc.fund_id) {
            return Err(AppError::bad_request_code(
                "INVALID_PAYROLL_ALLOCATION",
                "Alokasi dana payroll tidak boleh memuat fundId duplikat",
            ));
        }
    }
    Ok(())
}

pub fn validate_payroll_post_target(
    runs: &[PayrollRunRef],
    payroll_run_id: Uuid,
) -> Result<(&PayrollRunRef, Vec<&PayrollRunRef>), AppError> {
    let target = runs
        .iter()
        .find(|run| run.id == payroll_run_id)
        .ok_or_else(|| {
            AppError::not_found(format!("Payroll run {payroll_run_id} tidak ditemukan"))
        })?;
    if target.status != PayrollRunStatus::Approved {
        return Err(AppError::Conflict {
            code: None,
            message: "Hanya payroll run berstatus APPROVED yang dapat diposting ke keuangan"
                .to_owned(),
        });
    }
    let same_period: Vec<&PayrollRunRef> = runs
        .iter()
        .filter(|run| run.year == target.year && run.month == target.month)
        .collect();
    let is_superseded = same_period.iter().any(|run| {
        run.status == PayrollRunStatus::Approved
            && compare_payroll_run_order(run.kind, run.sequence, target.kind, target.sequence)
                .is_gt()
    });
    if is_superseded {
        return Err(AppError::conflict(
            "SUPERSEDED_PAYROLL_RUN",
            format!("Payroll run {payroll_run_id} sudah digantikan oleh run APPROVED lebih baru"),
        ));
    }
    Ok((target, same_period))
}

pub fn validate_payroll_delta_and_funds<S: BuildHasher>(
    target_run: &PayrollRunRef,
    posted_entries: &[PostedIntegrationJournalRef],
    allocations: &[PayrollFundAllocationInput],
    cash_account: Option<CashAccountRow>,
    funds_by_id: &HashMap<Uuid, FundRow, S>,
) -> Result<ValidatedPayrollPost, AppError> {
    validate_payroll_allocation_inputs(allocations)?;
    let target_ref = payroll_source_ref(target_run.id);
    if posted_entries
        .iter()
        .any(|entry| entry.source_ref == target_ref)
    {
        return Err(AppError::conflict(
            "ALREADY_IMPORTED",
            format!("Payroll run {} sudah diimpor sebelumnya", target_run.id),
        ));
    }
    let posted_net_before =
        sum_i64_checked(posted_entries.iter().map(|entry| entry.cash_net_outflow))?;
    let delta_net = compute_non_zero_delta(target_run.totals.net, posted_net_before)?;
    let abs_delta = delta_net.checked_abs().ok_or_else(|| {
        AppError::bad_request_code(
            "INVALID_PAYROLL_ALLOCATION",
            "Nominal selisih payroll tidak valid",
        )
    })?;
    let allocated_sum = sum_i64_checked(allocations.iter().map(|alloc| alloc.amount))?;
    if allocated_sum != abs_delta {
        return Err(AppError::bad_request_code(
            "INVALID_PAYROLL_ALLOCATION",
            "Total alokasi dana payroll harus sama dengan nilai absolut deltaNet",
        ));
    }
    let cash_account =
        cash_account.ok_or_else(|| AppError::not_found("Akun kas tidak ditemukan"))?;
    if !cash_account.is_active {
        return Err(AppError::bad_request("Akun kas tidak aktif"));
    }
    let resolved_allocations = resolve_payroll_funds(allocations, funds_by_id)?;
    Ok(ValidatedPayrollPost {
        posted_net_before,
        delta_net,
        cash_account,
        resolved_allocations,
    })
}

fn compute_non_zero_delta(run_net: i64, posted_net_before: i64) -> Result<i64, AppError> {
    let delta_net = run_net.checked_sub(posted_net_before).ok_or_else(|| {
        AppError::bad_request_code(
            "INVALID_PAYROLL_ALLOCATION",
            "Selisih payroll melebihi batas nominal yang didukung",
        )
    })?;
    if delta_net == 0 {
        return Err(AppError::bad_request_code(
            "INVALID_PAYROLL_ALLOCATION",
            "Payroll run tidak memiliki selisih bersih untuk diposting",
        ));
    }
    Ok(delta_net)
}

fn resolve_payroll_funds<S: BuildHasher>(
    allocations: &[PayrollFundAllocationInput],
    funds_by_id: &HashMap<Uuid, FundRow, S>,
) -> Result<Vec<ResolvedPayrollFundAllocation>, AppError> {
    let mut resolved = Vec::with_capacity(allocations.len());
    for alloc in allocations {
        let fund = funds_by_id.get(&alloc.fund_id).ok_or_else(|| {
            AppError::not_found(format!("Dana {} tidak ditemukan", alloc.fund_id))
        })?;
        if fund.kind == FundKind::Savings {
            return Err(AppError::conflict(
                "SAVINGS_TRANSFER_FORBIDDEN",
                "Alokasi payroll tidak boleh menggunakan dana TABUNGAN",
            ));
        }
        if !fund.is_active {
            return Err(AppError::bad_request(format!(
                "Dana {} tidak aktif",
                fund.code
            )));
        }
        resolved.push(ResolvedPayrollFundAllocation {
            fund: fund.clone(),
            amount: alloc.amount,
        });
    }
    Ok(resolved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::payroll_runs::{PayrollRunKind, PayrollRunTotalsRef};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn make_run(
        id: Uuid,
        kind: PayrollRunKind,
        sequence: i32,
        status: PayrollRunStatus,
        net: i64,
    ) -> PayrollRunRef {
        PayrollRunRef {
            id,
            year: 2026,
            month: 11,
            kind,
            sequence,
            status,
            note: None,
            approved_at: Some("2026-11-29T10:00:00Z".to_owned()),
            created_at: "2026-11-28T09:00:00Z".to_owned(),
            totals: PayrollRunTotalsRef {
                employee_count: 10,
                gross: net + 50_000,
                deductions: 50_000,
                net,
            },
        }
    }

    #[test]
    fn computes_queue_delta_and_superseded_ordering() -> TestResult {
        let orig = Uuid::new_v4();
        let adj1 = Uuid::new_v4();
        let adj2 = Uuid::new_v4();
        let runs = vec![
            make_run(
                orig,
                PayrollRunKind::Original,
                1,
                PayrollRunStatus::Approved,
                1_000_000,
            ),
            make_run(
                adj1,
                PayrollRunKind::Adjustment,
                1,
                PayrollRunStatus::Approved,
                1_200_000,
            ),
            make_run(
                adj2,
                PayrollRunKind::Adjustment,
                2,
                PayrollRunStatus::Approved,
                1_150_000,
            ),
        ];
        let mut posted = HashMap::new();
        posted.insert(
            payroll_source_ref(orig),
            PostedIntegrationJournalRef {
                id: Uuid::new_v4(),
                entry_number: "KK-202612-0001".to_owned(),
                source_id: Some(orig),
                source_ref: payroll_source_ref(orig),
                cash_net_outflow: 1_000_000,
            },
        );
        let queue = build_payroll_run_queue(&runs, &posted)?;
        assert_eq!(queue.len(), 3);
        assert_eq!(queue[0].id, adj2);
        assert!(!queue[0].superseded);
        assert_eq!(queue[0].posted_net, 1_000_000);
        assert_eq!(queue[0].delta_net, 150_000);
        assert!(queue[1].superseded);
        assert!(queue[2].superseded);
        Ok(())
    }

    #[test]
    fn rejects_superseded_and_draft_targets() {
        let orig = make_run(
            Uuid::new_v4(),
            PayrollRunKind::Original,
            1,
            PayrollRunStatus::Approved,
            1_000_000,
        );
        let adj = make_run(
            Uuid::new_v4(),
            PayrollRunKind::Adjustment,
            1,
            PayrollRunStatus::Approved,
            1_200_000,
        );
        let draft = make_run(
            Uuid::new_v4(),
            PayrollRunKind::Adjustment,
            2,
            PayrollRunStatus::Draft,
            1_300_000,
        );
        assert!(validate_payroll_post_target(&[orig.clone(), draft.clone()], draft.id).is_err());
        assert!(validate_payroll_post_target(&[orig.clone(), draft.clone()], orig.id).is_ok());
        assert!(matches!(
            validate_payroll_post_target(&[orig.clone(), adj], orig.id),
            Err(AppError::Conflict {
                code: Some(ref code),
                ..
            }) if code == "SUPERSEDED_PAYROLL_RUN"
        ));
    }
}
