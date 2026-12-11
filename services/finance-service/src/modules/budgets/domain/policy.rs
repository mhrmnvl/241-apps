use std::collections::{HashMap, HashSet};

use jiff::civil::Date;
use platform_core::error::AppError;
use uuid::Uuid;

use super::{BudgetLineDraftInput, BudgetPlanRecord, NormalizedBudgetLineInput};
use crate::modules::funds::{CategoryRow, FundRow};
use crate::shared::enums::{BudgetPlanStatus, FundKind};

pub const MAX_PLAN_NAME_LEN: usize = 150;
pub const MAX_LINE_NOTE_LEN: usize = 1000;

pub fn normalize_plan_name(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request_code(
            "INVALID_BUDGET_CONFIGURATION",
            "Nama rencana anggaran wajib diisi",
        ));
    }
    if trimmed.chars().count() > MAX_PLAN_NAME_LEN {
        return Err(AppError::bad_request_code(
            "INVALID_BUDGET_CONFIGURATION",
            format!("Nama rencana anggaran maksimal {MAX_PLAN_NAME_LEN} karakter"),
        ));
    }
    Ok(trimmed.to_owned())
}

pub fn normalize_budget_note(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().count() > MAX_LINE_NOTE_LEN {
        return Err(AppError::bad_request_code(
            "INVALID_BUDGET_CONFIGURATION",
            format!("Catatan baris anggaran maksimal {MAX_LINE_NOTE_LEN} karakter"),
        ));
    }
    Ok(Some(trimmed.to_owned()))
}

pub fn assert_valid_date_range(start_date: Date, end_date: Date) -> Result<(), AppError> {
    if start_date >= end_date {
        return Err(AppError::bad_request_code(
            "INVALID_BUDGET_CONFIGURATION",
            "startDate harus lebih awal dari endDate",
        ));
    }
    Ok(())
}

pub fn assert_budget_line_inputs(lines: &[BudgetLineDraftInput]) -> Result<(), AppError> {
    if lines.is_empty() {
        return Err(AppError::bad_request_code(
            "BUDGET_PLAN_EMPTY",
            "Minimal satu baris anggaran wajib diisi",
        ));
    }
    let mut seen_pairs = HashSet::with_capacity(lines.len());
    for line in lines {
        if line.planned_amount <= 0 {
            return Err(AppError::bad_request_code(
                "INVALID_BUDGET_CONFIGURATION",
                "plannedAmount harus lebih besar dari nol",
            ));
        }
        let _ = normalize_budget_note(line.note.as_deref())?;
        if !seen_pairs.insert((line.fund_id, line.category_id)) {
            return Err(AppError::bad_request_code(
                "INVALID_BUDGET_CONFIGURATION",
                "Duplikat baris anggaran (fundId, categoryId) tidak diperbolehkan",
            ));
        }
    }
    Ok(())
}

pub fn validate_resolved_budget_lines<S: std::hash::BuildHasher>(
    lines: &[BudgetLineDraftInput],
    funds_by_id: &HashMap<Uuid, FundRow, S>,
    categories_by_id: &HashMap<Uuid, CategoryRow, S>,
) -> Result<Vec<NormalizedBudgetLineInput>, AppError> {
    assert_budget_line_inputs(lines)?;
    let mut normalized = Vec::with_capacity(lines.len());
    for line in lines {
        let Some(fund) = funds_by_id.get(&line.fund_id) else {
            return Err(AppError::not_found(format!(
                "Dana {} tidak ditemukan",
                line.fund_id
            )));
        };
        if fund.kind == FundKind::Savings {
            return Err(AppError::conflict(
                "SAVINGS_TRANSFER_FORBIDDEN",
                "Baris anggaran tidak boleh menargetkan dana TABUNGAN",
            ));
        }
        if !fund.is_active {
            return Err(AppError::bad_request_code(
                "INVALID_BUDGET_CONFIGURATION",
                format!("Dana {} tidak aktif", fund.code),
            ));
        }
        let Some(category) = categories_by_id.get(&line.category_id) else {
            return Err(AppError::not_found(format!(
                "Kategori transaksi {} tidak ditemukan",
                line.category_id
            )));
        };
        if category.fund_id != fund.id {
            return Err(AppError::bad_request_code(
                "INVALID_BUDGET_CONFIGURATION",
                format!(
                    "Kategori transaksi {} tidak termasuk dalam dana {}",
                    category.code, fund.code
                ),
            ));
        }
        if !category.is_active {
            return Err(AppError::bad_request_code(
                "INVALID_BUDGET_CONFIGURATION",
                format!("Kategori transaksi {} tidak aktif", category.code),
            ));
        }
        normalized.push(NormalizedBudgetLineInput {
            fund_id: fund.id,
            category_id: category.id,
            planned_amount: line.planned_amount,
            note: normalize_budget_note(line.note.as_deref())?,
        });
    }
    Ok(normalized)
}

pub fn assert_budget_draft_status(status: BudgetPlanStatus) -> Result<(), AppError> {
    if status != BudgetPlanStatus::Draft {
        return Err(AppError::conflict(
            "BUDGET_PLAN_NOT_DRAFT",
            "Hanya rencana anggaran berstatus DRAFT yang dapat diubah atau disetujui",
        ));
    }
    Ok(())
}

pub fn assert_approvable_budget_plan(plan: &BudgetPlanRecord) -> Result<(), AppError> {
    assert_budget_draft_status(plan.status)?;
    if plan.lines.is_empty() {
        return Err(AppError::bad_request_code(
            "BUDGET_PLAN_EMPTY",
            "Tidak dapat menyetujui rencana anggaran tanpa baris anggaran",
        ));
    }
    assert_valid_date_range(plan.start_date, plan.end_date)?;
    Ok(())
}

pub fn assert_revisable_budget_plan(plan: &BudgetPlanRecord) -> Result<(), AppError> {
    if plan.status != BudgetPlanStatus::Approved {
        return Err(AppError::Conflict {
            code: None,
            message: "Hanya rencana anggaran berstatus APPROVED yang dapat direvisi".to_owned(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;

    use super::*;
    use crate::shared::enums::{CategoryDirection, CategoryScope, FundRestriction};

    fn sample_fund(id: Uuid) -> FundRow {
        let now = Timestamp::now();
        FundRow {
            id,
            code: "SPP".to_owned(),
            name: "SPP".to_owned(),
            restriction: FundRestriction::Unrestricted,
            kind: FundKind::Operational,
            description: None,
            is_system: false,
            is_active: true,
            sort_order: 1,
            created_at: now,
            updated_at: now,
        }
    }

    fn sample_cat(id: Uuid, fund_id: Uuid) -> CategoryRow {
        let now = Timestamp::now();
        CategoryRow {
            id,
            fund_id,
            code: "PPDB_IN".to_owned(),
            name: "PPDB".to_owned(),
            direction: CategoryDirection::Inflow,
            scope: CategoryScope::General,
            coa_account_id: Uuid::new_v4(),
            is_active: true,
            created_at: now,
            updated_at: now,
        }
    }

    #[test]
    fn rejects_empty_oversized_note_and_category_fund_mismatch() {
        assert_eq!(normalize_budget_note(Some("   ")).ok(), Some(None));
        assert!(normalize_budget_note(Some(&"x".repeat(MAX_LINE_NOTE_LEN + 1))).is_err());

        let f1 = Uuid::new_v4();
        let f2 = Uuid::new_v4();
        let c2 = Uuid::new_v4();
        let funds = HashMap::from([(f1, sample_fund(f1))]);
        let cats = HashMap::from([(c2, sample_cat(c2, f2))]);
        let err = validate_resolved_budget_lines(
            &[BudgetLineDraftInput {
                fund_id: f1,
                category_id: c2,
                planned_amount: 100_000,
                note: None,
            }],
            &funds,
            &cats,
        );
        assert!(matches!(
            err,
            Err(AppError::BadRequest {
                code: Some(ref code),
                ..
            }) if code == "INVALID_BUDGET_CONFIGURATION"
        ));
    }
}
