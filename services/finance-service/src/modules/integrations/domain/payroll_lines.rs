use platform_core::error::AppError;
use uuid::Uuid;

use super::payroll::ResolvedPayrollFundAllocation;
use super::payroll_queue::{format_payroll_period_label, payroll_kind_label};
use crate::modules::accounts::AccountRow;
use crate::modules::funds::{CategoryRow, FundRow};
use crate::modules::ledger::PostJournalLineInput;
use crate::platform::payroll_runs::PayrollRunRef;
use crate::shared::enums::{AccountType, CategoryDirection};

pub const MAX_RECOVERY_CODE_LEN: usize = 20;
pub const PAYROLL_EXPENSE_COA_CODE: &str = "5101";
pub const PREFERRED_PAYROLL_CATEGORY_CODES: [&str; 4] = [
    "GAJI_HONOR_PEGAWAI",
    "BELANJA_HONOR_BOS",
    "KEPANITIAAN_PPDB",
    "HONOR_PENGAWAS",
];

#[derive(Debug, Clone)]
pub struct PayrollLineAllocation {
    pub fund: FundRow,
    pub amount: i64,
    pub category_id: Uuid,
}

pub fn normalize_recovery_account_code(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.chars().count() > MAX_RECOVERY_CODE_LEN {
        return Err(AppError::bad_request_code(
            "INVALID_PAYROLL_ALLOCATION",
            format!("Kode akun pemulihan harus 1-{MAX_RECOVERY_CODE_LEN} karakter"),
        ));
    }
    Ok(Some(trimmed.to_owned()))
}

pub fn validate_payroll_contra_account(
    account: Option<AccountRow>,
    code: &str,
    is_recovery: bool,
) -> Result<AccountRow, AppError> {
    let account = account.ok_or_else(|| {
        if is_recovery {
            AppError::not_found(format!("Akun pemulihan {code} tidak ditemukan"))
        } else {
            AppError::not_found(format!("Akun beban payroll {code} tidak ditemukan"))
        }
    })?;
    if is_recovery {
        let valid_type = matches!(
            account.account_type,
            AccountType::Revenue | AccountType::Expense
        );
        if !account.is_active || !account.is_posting || !valid_type {
            return Err(AppError::bad_request_code(
                "INVALID_PAYROLL_ALLOCATION",
                format!(
                    "Akun pemulihan {code} harus berupa akun posting aktif bertipe REVENUE atau EXPENSE"
                ),
            ));
        }
        return Ok(account);
    }
    if !account.is_active || !account.is_posting {
        return Err(AppError::bad_request(format!(
            "Akun beban payroll {code} harus berupa akun posting aktif"
        )));
    }
    Ok(account)
}

#[must_use]
pub fn pick_payroll_category_id_for_fund(
    categories: &[CategoryRow],
    target_account: &AccountRow,
    fund_id: Uuid,
) -> Option<Uuid> {
    let expected_direction = if target_account.account_type == AccountType::Revenue {
        CategoryDirection::Inflow
    } else {
        CategoryDirection::Outflow
    };
    let matches: Vec<&CategoryRow> = categories
        .iter()
        .filter(|cat| {
            cat.fund_id == fund_id
                && cat.is_active
                && cat.coa_account_id == target_account.id
                && cat.direction == expected_direction
        })
        .collect();
    for preferred in PREFERRED_PAYROLL_CATEGORY_CODES {
        if let Some(found) = matches.iter().find(|cat| cat.code == preferred) {
            return Some(found.id);
        }
    }
    matches.first().map(|cat| cat.id)
}

pub fn resolve_payroll_line_allocations(
    resolved_allocations: &[ResolvedPayrollFundAllocation],
    categories: &[CategoryRow],
    contra_account: &AccountRow,
) -> Result<Vec<PayrollLineAllocation>, AppError> {
    let mut line_allocations = Vec::with_capacity(resolved_allocations.len());
    for alloc in resolved_allocations {
        let category_id =
            pick_payroll_category_id_for_fund(categories, contra_account, alloc.fund.id)
                .ok_or_else(|| {
                    AppError::bad_request_code(
                        "INVALID_PAYROLL_ALLOCATION",
                        format!(
                            "Pos {} belum memiliki kategori aktif untuk akun {}",
                            alloc.fund.name, contra_account.code
                        ),
                    )
                })?;
        line_allocations.push(PayrollLineAllocation {
            fund: alloc.fund.clone(),
            amount: alloc.amount,
            category_id,
        });
    }
    Ok(line_allocations)
}

#[must_use]
pub fn build_payroll_import_journal_lines(
    run: &PayrollRunRef,
    delta_net: i64,
    cash_coa_account_id: Uuid,
    contra_account_id: Uuid,
    allocations: &[PayrollLineAllocation],
) -> Vec<PostJournalLineInput> {
    let period_label = format_payroll_period_label(run.year, run.month);
    let mut lines = Vec::with_capacity(allocations.len() * 2);
    if delta_net > 0 {
        for alloc in allocations {
            let memo = format!("Pembayaran gaji {period_label} ({})", alloc.fund.code);
            lines.push(PostJournalLineInput {
                account_id: contra_account_id,
                fund_id: Some(alloc.fund.id),
                category_id: Some(alloc.category_id),
                debit: alloc.amount,
                credit: 0,
                memo: Some(memo.clone()),
            });
            lines.push(PostJournalLineInput {
                account_id: cash_coa_account_id,
                fund_id: Some(alloc.fund.id),
                category_id: None,
                debit: 0,
                credit: alloc.amount,
                memo: Some(memo),
            });
        }
        return lines;
    }
    for alloc in allocations {
        let memo = format!(
            "Penyesuaian turun gaji {period_label} ({})",
            alloc.fund.code
        );
        lines.push(PostJournalLineInput {
            account_id: cash_coa_account_id,
            fund_id: Some(alloc.fund.id),
            category_id: None,
            debit: alloc.amount,
            credit: 0,
            memo: Some(memo.clone()),
        });
        lines.push(PostJournalLineInput {
            account_id: contra_account_id,
            fund_id: Some(alloc.fund.id),
            category_id: Some(alloc.category_id),
            debit: 0,
            credit: alloc.amount,
            memo: Some(memo),
        });
    }
    lines
}

#[must_use]
pub fn build_payroll_journal_description(run: &PayrollRunRef, is_negative: bool) -> String {
    let period_label = format_payroll_period_label(run.year, run.month);
    let kind_label = payroll_kind_label(run.kind);
    if is_negative {
        format!(
            "Penyesuaian turun gaji {period_label} ({kind_label} #{})",
            run.sequence
        )
    } else {
        format!(
            "Pembayaran gaji {period_label} ({kind_label} #{})",
            run.sequence
        )
    }
}
