use std::collections::HashMap;

use chrono::NaiveDate;

use super::isak35::{
    RawRestrictedAccountAggregate, accumulate_row, add_tri, make_tri, sorted_rows, sub_tri,
    sum_rows,
};
use super::isak35_types::{
    BalanceSheetAccountRow, BalanceSheetReport, BalanceSheetTotals, TriColumnAmount,
};
use crate::shared::enums::{AccountType, NormalBalance};

#[must_use]
pub fn build_balance_sheet_report(
    as_of_date: NaiveDate,
    aggregates: &[RawRestrictedAccountAggregate],
) -> BalanceSheetReport {
    let mut asset_map = HashMap::new();
    let mut liability_map = HashMap::new();
    let mut net_asset_map = HashMap::new();
    let mut acc_revenue = TriColumnAmount::default();
    let mut acc_contra = TriColumnAmount::default();
    let mut acc_expense = TriColumnAmount::default();

    for agg in aggregates {
        let dc = agg.debit.saturating_sub(agg.credit);
        let cd = agg.credit.saturating_sub(agg.debit);
        match (agg.account_type, agg.normal_balance) {
            (AccountType::Asset, _) => accumulate_row(&mut asset_map, agg, dc),
            (AccountType::Liability, _) => accumulate_row(&mut liability_map, agg, cd),
            (AccountType::NetAsset, _) => accumulate_row(&mut net_asset_map, agg, cd),
            (AccountType::Revenue, NormalBalance::Credit) => {
                acc_revenue = add_tri(acc_revenue, make_tri(agg.restriction, cd));
            }
            (AccountType::Revenue, NormalBalance::Debit) => {
                acc_contra = add_tri(acc_contra, make_tri(agg.restriction, dc));
            }
            (AccountType::Expense, _) => {
                acc_expense = add_tri(acc_expense, make_tri(agg.restriction, dc));
            }
        }
    }

    let asset_items: Vec<BalanceSheetAccountRow> = sorted_rows(asset_map);
    let liability_items: Vec<BalanceSheetAccountRow> = sorted_rows(liability_map);
    let net_asset_items: Vec<BalanceSheetAccountRow> = sorted_rows(net_asset_map);
    let assets = sum_rows(&asset_items);
    let liabilities = sum_rows(&liability_items);
    let accumulated_surplus = sub_tri(sub_tri(acc_revenue, acc_contra), acc_expense);
    let net_assets = add_tri(sum_rows(&net_asset_items), accumulated_surplus);
    let liabilities_and_net_assets = add_tri(liabilities, net_assets);
    let is_balanced = assets == liabilities_and_net_assets;

    BalanceSheetReport {
        as_of_date,
        asset_items,
        liability_items,
        net_asset_items,
        accumulated_surplus,
        totals: BalanceSheetTotals {
            assets,
            liabilities,
            net_assets,
            liabilities_and_net_assets,
        },
        is_balanced,
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::shared::enums::FundRestriction;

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

    fn sample_rows() -> Vec<RawRestrictedAccountAggregate> {
        use AccountType::{Asset, Liability, NetAsset, Revenue};
        use FundRestriction::{Restricted, Unrestricted};
        use NormalBalance::{Credit, Debit};
        [
            ("1101", Asset, Debit, Unrestricted, 950_000, 0),
            ("1101", Asset, Debit, Restricted, 1_050_000, 0),
            ("2101", Liability, Credit, Restricted, 0, 100_000),
            ("3101", NetAsset, Credit, Unrestricted, 0, 750_000),
            ("3201", NetAsset, Credit, Restricted, 0, 650_000),
            ("4101", Revenue, Credit, Unrestricted, 0, 200_000),
            ("4104", Revenue, Credit, Restricted, 0, 300_000),
        ]
        .into_iter()
        .map(|(c, t, n, r, d, cr)| raw(c, t, n, r, d, cr))
        .collect()
    }

    #[test]
    fn balance_sheet_is_balanced_across_all_three_columns() {
        let as_of = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap_or(NaiveDate::MIN);
        let sheet = build_balance_sheet_report(as_of, &sample_rows());
        assert!(sheet.is_balanced);
        assert_eq!(sheet.totals.assets.total, 2_000_000);
    }
}
