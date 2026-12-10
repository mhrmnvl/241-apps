use std::collections::HashMap;

use chrono::NaiveDate;
use uuid::Uuid;

use super::isak35_types::{ActivityLineRow, ActivityReport, TriColumnAmount};
use crate::shared::enums::{AccountType, FundRestriction, JournalSourceType, NormalBalance};

#[derive(Debug, Clone)]
pub struct RawRestrictedAccountAggregate {
    pub account_id: Uuid,
    pub account_code: String,
    pub account_name: String,
    pub account_type: AccountType,
    pub normal_balance: NormalBalance,
    pub restriction: FundRestriction,
    pub debit: i64,
    pub credit: i64,
}

#[derive(Debug, Clone)]
pub struct RawActivityAggregate {
    pub account: RawRestrictedAccountAggregate,
    pub effective_source_type: JournalSourceType,
}

pub(super) fn add_tri(a: TriColumnAmount, b: TriColumnAmount) -> TriColumnAmount {
    TriColumnAmount {
        unrestricted: a.unrestricted.saturating_add(b.unrestricted),
        restricted: a.restricted.saturating_add(b.restricted),
        total: a.total.saturating_add(b.total),
    }
}

pub(super) fn sub_tri(a: TriColumnAmount, b: TriColumnAmount) -> TriColumnAmount {
    TriColumnAmount {
        unrestricted: a.unrestricted.saturating_sub(b.unrestricted),
        restricted: a.restricted.saturating_sub(b.restricted),
        total: a.total.saturating_sub(b.total),
    }
}

pub(super) fn make_tri(restriction: FundRestriction, value: i64) -> TriColumnAmount {
    match restriction {
        FundRestriction::Restricted => TriColumnAmount {
            unrestricted: 0,
            restricted: value,
            total: value,
        },
        FundRestriction::Unrestricted => TriColumnAmount {
            unrestricted: value,
            restricted: 0,
            total: value,
        },
    }
}

pub(super) fn accumulate_row(
    map: &mut HashMap<Uuid, ActivityLineRow>,
    agg: &RawRestrictedAccountAggregate,
    amount: i64,
) {
    let entry = map
        .entry(agg.account_id)
        .or_insert_with(|| ActivityLineRow {
            account_id: agg.account_id,
            account_code: agg.account_code.clone(),
            account_name: agg.account_name.clone(),
            unrestricted: 0,
            restricted: 0,
            total: 0,
        });
    match agg.restriction {
        FundRestriction::Restricted => entry.restricted = entry.restricted.saturating_add(amount),
        FundRestriction::Unrestricted => {
            entry.unrestricted = entry.unrestricted.saturating_add(amount);
        }
    }
    entry.total = entry.unrestricted.saturating_add(entry.restricted);
}

pub(super) fn sorted_rows(map: HashMap<Uuid, ActivityLineRow>) -> Vec<ActivityLineRow> {
    let mut rows: Vec<ActivityLineRow> = map.into_values().collect();
    rows.sort_by(|left, right| left.account_code.cmp(&right.account_code));
    rows
}

pub(super) fn sum_rows(rows: &[ActivityLineRow]) -> TriColumnAmount {
    rows.iter().fold(TriColumnAmount::default(), |acc, row| {
        add_tri(
            acc,
            TriColumnAmount {
                unrestricted: row.unrestricted,
                restricted: row.restricted,
                total: row.total,
            },
        )
    })
}

#[must_use]
pub fn build_activity_report(
    from_date: NaiveDate,
    to_date: NaiveDate,
    beginning_unrestricted: i64,
    beginning_restricted: i64,
    aggregates: &[RawActivityAggregate],
) -> ActivityReport {
    let mut revenue_map = HashMap::new();
    let mut contra_revenue_map = HashMap::new();
    let mut expense_map = HashMap::new();
    let mut reclassification = TriColumnAmount::default();
    let mut other_changes = TriColumnAmount::default();

    for item in aggregates {
        let agg = &item.account;
        match (agg.account_type, agg.normal_balance) {
            (AccountType::Revenue, NormalBalance::Credit) => {
                accumulate_row(&mut revenue_map, agg, agg.credit.saturating_sub(agg.debit));
            }
            (AccountType::Revenue, NormalBalance::Debit) => {
                accumulate_row(
                    &mut contra_revenue_map,
                    agg,
                    agg.debit.saturating_sub(agg.credit),
                );
            }
            (AccountType::Expense, _) => {
                accumulate_row(&mut expense_map, agg, agg.debit.saturating_sub(agg.credit));
            }
            (AccountType::NetAsset, _) => {
                let tri = make_tri(agg.restriction, agg.credit.saturating_sub(agg.debit));
                if item.effective_source_type == JournalSourceType::FundTransfer {
                    reclassification = add_tri(reclassification, tri);
                } else {
                    other_changes = add_tri(other_changes, tri);
                }
            }
            _ => {}
        }
    }

    finalize_activity(
        from_date,
        to_date,
        beginning_unrestricted,
        beginning_restricted,
        sorted_rows(revenue_map),
        sorted_rows(contra_revenue_map),
        sorted_rows(expense_map),
        reclassification,
        other_changes,
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "internal assembly helper separating aggregation from totals"
)]
fn finalize_activity(
    from_date: NaiveDate,
    to_date: NaiveDate,
    beginning_unrestricted: i64,
    beginning_restricted: i64,
    revenues: Vec<ActivityLineRow>,
    contra_revenues: Vec<ActivityLineRow>,
    expenses: Vec<ActivityLineRow>,
    net_asset_reclassification: TriColumnAmount,
    net_asset_other_changes: TriColumnAmount,
) -> ActivityReport {
    let total_revenue = sum_rows(&revenues);
    let total_contra_revenue = sum_rows(&contra_revenues);
    let net_revenue = sub_tri(total_revenue, total_contra_revenue);
    let total_expense = sum_rows(&expenses);
    let surplus_deficit = sub_tri(net_revenue, total_expense);
    let change_in_net_assets = add_tri(
        add_tri(surplus_deficit, net_asset_reclassification),
        net_asset_other_changes,
    );
    let beginning_net_assets = TriColumnAmount {
        unrestricted: beginning_unrestricted,
        restricted: beginning_restricted,
        total: beginning_unrestricted.saturating_add(beginning_restricted),
    };
    ActivityReport {
        from_date,
        to_date,
        revenues,
        contra_revenues,
        expenses,
        total_revenue,
        total_contra_revenue,
        net_revenue,
        total_expense,
        surplus_deficit,
        net_asset_reclassification,
        net_asset_other_changes,
        change_in_net_assets,
        beginning_net_assets,
        ending_net_assets: add_tri(beginning_net_assets, change_in_net_assets),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(
        code: &str,
        account_type: AccountType,
        normal_balance: NormalBalance,
        restriction: FundRestriction,
        debit: i64,
        credit: i64,
    ) -> RawRestrictedAccountAggregate {
        RawRestrictedAccountAggregate {
            account_id: Uuid::new_v4(),
            account_code: code.to_owned(),
            account_name: code.to_owned(),
            account_type,
            normal_balance,
            restriction,
            debit,
            credit,
        }
    }

    fn act_row(
        code: &str,
        account_type: AccountType,
        normal_balance: NormalBalance,
        restriction: FundRestriction,
        effective_source_type: JournalSourceType,
        debit: i64,
        credit: i64,
    ) -> RawActivityAggregate {
        RawActivityAggregate {
            account: raw(
                code,
                account_type,
                normal_balance,
                restriction,
                debit,
                credit,
            ),
            effective_source_type,
        }
    }

    #[test]
    fn computes_isak35_activity_with_contra_revenue_and_reclassification() {
        let from = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap_or(NaiveDate::MIN);
        let to = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap_or(NaiveDate::MIN);
        let rows = vec![
            act_row(
                "4101",
                AccountType::Revenue,
                NormalBalance::Credit,
                FundRestriction::Unrestricted,
                JournalSourceType::BillIssue,
                0,
                600_000,
            ),
            act_row(
                "4901",
                AccountType::Revenue,
                NormalBalance::Debit,
                FundRestriction::Unrestricted,
                JournalSourceType::BillWaiver,
                100_000,
                0,
            ),
            act_row(
                "3101",
                AccountType::NetAsset,
                NormalBalance::Credit,
                FundRestriction::Unrestricted,
                JournalSourceType::FundTransfer,
                250_000,
                0,
            ),
            act_row(
                "3201",
                AccountType::NetAsset,
                NormalBalance::Credit,
                FundRestriction::Restricted,
                JournalSourceType::FundTransfer,
                0,
                250_000,
            ),
        ];
        let report = build_activity_report(from, to, 1_000_000, 500_000, &rows);
        assert_eq!(report.net_revenue.unrestricted, 500_000);
        assert_eq!(report.net_asset_reclassification.unrestricted, -250_000);
        assert_eq!(report.net_asset_reclassification.restricted, 250_000);
        assert_eq!(report.net_asset_reclassification.total, 0);
        assert_eq!(report.ending_net_assets.unrestricted, 1_250_000);
        assert_eq!(report.ending_net_assets.restricted, 750_000);
    }
}
