use chrono::NaiveDate;
use uuid::Uuid;

use super::types::{TrialBalanceReport, TrialBalanceRow};
use crate::shared::enums::{AccountType, NormalBalance};

#[derive(Debug, Clone)]
pub struct RawTrialBalanceRow {
    pub account_id: Uuid,
    pub account_code: String,
    pub account_name: String,
    pub account_type: AccountType,
    pub normal_balance: NormalBalance,
    pub opening_debit: i64,
    pub opening_credit: i64,
    pub period_debit: i64,
    pub period_credit: i64,
}

#[must_use]
pub fn build_trial_balance_report(
    from_date: Option<NaiveDate>,
    as_of_date: NaiveDate,
    fund_id: Option<Uuid>,
    raw_rows: Vec<RawTrialBalanceRow>,
) -> TrialBalanceReport {
    let mut rows: Vec<TrialBalanceRow> = raw_rows
        .into_iter()
        .filter_map(normalize_trial_balance_row)
        .collect();
    rows.sort_by(|left, right| left.account_code.cmp(&right.account_code));

    let total_opening_debit = sum_col(&rows, |r| r.opening_debit);
    let total_opening_credit = sum_col(&rows, |r| r.opening_credit);
    let total_period_debit = sum_col(&rows, |r| r.period_debit);
    let total_period_credit = sum_col(&rows, |r| r.period_credit);
    let total_debit = sum_col(&rows, |r| r.ending_debit);
    let total_credit = sum_col(&rows, |r| r.ending_credit);
    let is_balanced = total_debit == total_credit && total_period_debit == total_period_credit;

    TrialBalanceReport {
        from_date,
        as_of_date,
        fund_id,
        rows,
        total_opening_debit,
        total_opening_credit,
        total_period_debit,
        total_period_credit,
        total_debit,
        total_credit,
        is_balanced,
    }
}

fn normalize_trial_balance_row(raw: RawTrialBalanceRow) -> Option<TrialBalanceRow> {
    let opening_net = raw.opening_debit.saturating_sub(raw.opening_credit);
    let (opening_debit, opening_credit) = split_signed(opening_net);
    let ending_net = opening_net.saturating_add(raw.period_debit.saturating_sub(raw.period_credit));
    let (ending_debit, ending_credit) = split_signed(ending_net);

    if opening_debit == 0
        && opening_credit == 0
        && raw.period_debit == 0
        && raw.period_credit == 0
        && ending_debit == 0
        && ending_credit == 0
    {
        return None;
    }

    Some(TrialBalanceRow {
        account_id: raw.account_id,
        account_code: raw.account_code,
        account_name: raw.account_name,
        account_type: raw.account_type,
        normal_balance: raw.normal_balance,
        opening_debit,
        opening_credit,
        period_debit: raw.period_debit,
        period_credit: raw.period_credit,
        ending_debit,
        ending_credit,
    })
}

fn split_signed(net: i64) -> (i64, i64) {
    match net.cmp(&0) {
        std::cmp::Ordering::Greater => (net, 0),
        std::cmp::Ordering::Less => (0, net.saturating_neg()),
        std::cmp::Ordering::Equal => (0, 0),
    }
}

fn sum_col(rows: &[TrialBalanceRow], pick: impl Fn(&TrialBalanceRow) -> i64) -> i64 {
    rows.iter()
        .fold(0_i64, |acc, row| acc.saturating_add(pick(row)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tb_row(
        code: &str,
        account_type: AccountType,
        normal_balance: NormalBalance,
        opening: (i64, i64),
        period: (i64, i64),
    ) -> RawTrialBalanceRow {
        RawTrialBalanceRow {
            account_id: Uuid::new_v4(),
            account_code: code.to_owned(),
            account_name: code.to_owned(),
            account_type,
            normal_balance,
            opening_debit: opening.0,
            opening_credit: opening.1,
            period_debit: period.0,
            period_credit: period.1,
        }
    }

    #[test]
    fn computes_balanced_trial_balance_and_skips_zero_rows() {
        let from = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap_or(NaiveDate::MIN);
        let as_of = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap_or(NaiveDate::MIN);
        let report = build_trial_balance_report(
            Some(from),
            as_of,
            None,
            vec![
                tb_row(
                    "1101",
                    AccountType::Asset,
                    NormalBalance::Debit,
                    (1_000_000, 0),
                    (500_000, 200_000),
                ),
                tb_row(
                    "3101",
                    AccountType::NetAsset,
                    NormalBalance::Credit,
                    (0, 1_000_000),
                    (0, 0),
                ),
                tb_row(
                    "4101",
                    AccountType::Revenue,
                    NormalBalance::Credit,
                    (0, 0),
                    (0, 500_000),
                ),
                tb_row(
                    "5104",
                    AccountType::Expense,
                    NormalBalance::Debit,
                    (0, 0),
                    (200_000, 0),
                ),
                tb_row(
                    "9999",
                    AccountType::Expense,
                    NormalBalance::Debit,
                    (0, 0),
                    (0, 0),
                ),
            ],
        );
        assert_eq!(report.rows.len(), 4);
        assert_eq!(report.total_debit, 1_500_000);
        assert_eq!(report.total_credit, 1_500_000);
        assert!(report.is_balanced);
    }
}
