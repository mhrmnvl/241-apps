use std::collections::HashMap;
use std::hash::BuildHasher;

use chrono::NaiveDate;
use uuid::Uuid;

use super::stage2_types::{
    SavingsAccountTotalsRecord, SavingsCardReport, SavingsRecapItem, SavingsRecapReport,
    SavingsRecapTotals,
};
use crate::modules::savings::{SavingsAccountRow, SavingsTransactionRow};
use crate::platform::student_lookup::StudentLookupRef;
use crate::shared::enums::{SavingsTxStatus, SavingsTxType};

#[must_use]
pub fn build_savings_recap_report<S: BuildHasher>(
    as_of_date: NaiveDate,
    accounts: &[SavingsAccountTotalsRecord],
    students_by_user_id: &HashMap<Uuid, StudentLookupRef, S>,
) -> SavingsRecapReport {
    let mut items: Vec<SavingsRecapItem> = accounts
        .iter()
        .map(|account| map_recap_item(account, students_by_user_id.get(&account.user_id)))
        .collect();
    items.sort_by(|left, right| {
        let left_key = left
            .student_name
            .as_deref()
            .or(left.nis.as_deref())
            .unwrap_or("");
        let right_key = right
            .student_name
            .as_deref()
            .or(right.nis.as_deref())
            .unwrap_or("");
        left_key
            .cmp(right_key)
            .then_with(|| left.user_id.cmp(&right.user_id))
            .then_with(|| left.account_id.cmp(&right.account_id))
    });
    let totals = sum_recap_totals(&items);
    SavingsRecapReport {
        as_of_date,
        items,
        totals,
    }
}

fn map_recap_item(
    account: &SavingsAccountTotalsRecord,
    student: Option<&StudentLookupRef>,
) -> SavingsRecapItem {
    SavingsRecapItem {
        account_id: account.id,
        user_id: account.user_id,
        student_id: student.map(|s| s.id),
        student_name: student.and_then(|s| s.full_name.clone()),
        nis: student.map(|s| s.nis.clone()),
        grade_name: student.and_then(|s| s.grade_name.clone()),
        is_active: account.is_active,
        total_deposits: account.total_deposits,
        total_withdrawals: account.total_withdrawals,
        current_balance: account.current_balance,
    }
}

fn sum_recap_totals(items: &[SavingsRecapItem]) -> SavingsRecapTotals {
    SavingsRecapTotals {
        account_count: items.len(),
        total_deposits: items
            .iter()
            .fold(0_i64, |a, i| a.saturating_add(i.total_deposits)),
        total_withdrawals: items
            .iter()
            .fold(0_i64, |a, i| a.saturating_add(i.total_withdrawals)),
        total_savings_liability: items
            .iter()
            .fold(0_i64, |a, i| a.saturating_add(i.current_balance)),
    }
}

#[must_use]
pub fn build_savings_card_report(
    as_of_date: NaiveDate,
    user_id: Uuid,
    student: Option<&StudentLookupRef>,
    account: Option<&SavingsAccountRow>,
    transactions: Vec<SavingsTransactionRow>,
) -> SavingsCardReport {
    let total_deposits = transactions
        .iter()
        .filter(|tx| {
            tx.status == SavingsTxStatus::Posted && tx.tx_type != SavingsTxType::Withdrawal
        })
        .fold(0_i64, |acc, tx| acc.saturating_add(tx.amount));
    let total_withdrawals = transactions
        .iter()
        .filter(|tx| {
            tx.status == SavingsTxStatus::Posted && tx.tx_type == SavingsTxType::Withdrawal
        })
        .fold(0_i64, |acc, tx| acc.saturating_add(tx.amount));

    SavingsCardReport {
        as_of_date,
        account_id: account.map(|a| a.id),
        user_id,
        student_id: student.map(|s| s.id),
        student_name: student.and_then(|s| s.full_name.clone()),
        nis: student.map(|s| s.nis.clone()),
        grade_name: student.and_then(|s| s.grade_name.clone()),
        is_active: account.is_none_or(|a| a.is_active),
        total_deposits,
        total_withdrawals,
        current_balance: account.map_or(0, |a| a.current_balance),
        transactions,
    }
}
