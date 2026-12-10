use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;

use chrono::NaiveDate;
use uuid::Uuid;

use super::{
    DashboardDailyReceiptSources, DashboardDailyReceipts, DashboardOpenPayerReceivableRow,
};
use crate::platform::academic_lookup::SemesterRef;
use crate::platform::student_lookup::{StudentLookupRef, StudentStatusFilter};

#[must_use]
pub fn compute_daily_receipts(
    date: NaiveDate,
    sources: &DashboardDailyReceiptSources,
) -> DashboardDailyReceipts {
    let mut spp: i64 = 0;
    let mut ppdb: i64 = sources.admission_import_net;
    let savings = sources.savings_deposits;
    let mut other: i64 = 0;

    for alloc in &sources.payment_allocations {
        if alloc.fee_type_code.to_ascii_uppercase().starts_with("SPP")
            || alloc.category_code == "UANG_SPP"
        {
            spp = spp.saturating_add(alloc.amount);
        } else if alloc.fund_code == "PPDB" {
            ppdb = ppdb.saturating_add(alloc.amount);
        } else {
            other = other.saturating_add(alloc.amount);
        }
    }

    for inflow in &sources.cash_inflows {
        if inflow.category_code == "UANG_SPP" {
            spp = spp.saturating_add(inflow.amount);
        } else if inflow.fund_code == "PPDB" {
            ppdb = ppdb.saturating_add(inflow.amount);
        } else {
            other = other.saturating_add(inflow.amount);
        }
    }

    let total = spp
        .saturating_add(ppdb)
        .saturating_add(savings)
        .saturating_add(other);
    DashboardDailyReceipts {
        date,
        spp,
        ppdb,
        savings,
        other,
        total,
    }
}

#[must_use]
pub fn split_active_and_alumni_receivables<S: BuildHasher>(
    rows: &[DashboardOpenPayerReceivableRow],
    students_by_user_id: &HashMap<Uuid, StudentLookupRef, S>,
    total_receivables: i64,
) -> (i64, i64, usize) {
    let mut alumni_receivables: i64 = 0;
    let mut alumni_payers: HashSet<Uuid> = HashSet::new();

    for row in rows {
        if row.remaining_amount <= 0 {
            continue;
        }
        if let Some(student) = students_by_user_id.get(&row.payer_user_id)
            && student.status == StudentStatusFilter::Graduated
        {
            alumni_receivables = alumni_receivables.saturating_add(row.remaining_amount);
            alumni_payers.insert(row.payer_user_id);
        }
    }

    let active_student_receivables = if total_receivables > alumni_receivables {
        total_receivables - alumni_receivables
    } else {
        0
    };
    (
        active_student_receivables,
        alumni_receivables,
        alumni_payers.len(),
    )
}

#[must_use]
pub fn pick_target_semester(
    semesters: &[SemesterRef],
    resolved_academic_year_id: Option<Uuid>,
) -> Option<&SemesterRef> {
    let scoped: Vec<&SemesterRef> = semesters
        .iter()
        .filter(|s| resolved_academic_year_id.is_none_or(|ay| s.academic_year_id == ay))
        .collect();
    if let Some(active) = scoped.iter().copied().find(|s| s.is_active) {
        return Some(active);
    }
    scoped.into_iter().max_by_key(|s| s.sequence)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::dashboard::domain::{
        DashboardDailyCashInflowRow, DashboardDailyPaymentAllocationRow,
    };

    #[test]
    fn computes_daily_receipts_without_double_counting() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap_or(NaiveDate::MIN);
        let receipts = compute_daily_receipts(
            date,
            &DashboardDailyReceiptSources {
                payment_allocations: vec![
                    DashboardDailyPaymentAllocationRow {
                        fee_type_code: "SPP_BULANAN".to_owned(),
                        fund_code: "SPP".to_owned(),
                        category_code: "UANG_SPP".to_owned(),
                        amount: 150_000,
                    },
                    DashboardDailyPaymentAllocationRow {
                        fee_type_code: "PPDB_GEDUNG".to_owned(),
                        fund_code: "PPDB".to_owned(),
                        category_code: "GEDUNG_PPDB".to_owned(),
                        amount: 500_000,
                    },
                    DashboardDailyPaymentAllocationRow {
                        fee_type_code: "LDKS".to_owned(),
                        fund_code: "KEGIATAN".to_owned(),
                        category_code: "IURAN_KEGIATAN".to_owned(),
                        amount: 250_000,
                    },
                ],
                cash_inflows: vec![
                    DashboardDailyCashInflowRow {
                        fund_code: "SPP".to_owned(),
                        category_code: "UANG_SPP".to_owned(),
                        amount: 50_000,
                    },
                    DashboardDailyCashInflowRow {
                        fund_code: "INFAQ".to_owned(),
                        category_code: "PENERIMAAN_INFAQ".to_owned(),
                        amount: 75_000,
                    },
                ],
                admission_import_net: 200_000,
                savings_deposits: 125_000,
            },
        );
        assert_eq!(receipts.spp, 200_000);
        assert_eq!(receipts.ppdb, 700_000);
        assert_eq!(receipts.savings, 125_000);
        assert_eq!(receipts.other, 325_000);
        assert_eq!(receipts.total, 1_350_000);
    }
}
