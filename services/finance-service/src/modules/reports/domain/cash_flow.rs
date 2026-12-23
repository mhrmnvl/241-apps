use std::collections::BTreeMap;

use jiff::civil::Date;
use uuid::Uuid;

use super::isak35_types::{CashFlowItem, CashFlowReport};
use crate::shared::enums::JournalSourceType;

#[derive(Debug, Clone)]
pub struct RawCashFlowAggregate {
    pub effective_source_type: JournalSourceType,
    pub category_id: Option<Uuid>,
    pub category_code: Option<String>,
    pub category_name: Option<String>,
    pub net: i64,
}

fn push_bucket(
    target: &mut BTreeMap<String, CashFlowItem>,
    code: String,
    category_name: Option<String>,
    row: &RawCashFlowAggregate,
) {
    target
        .entry(code.clone())
        .and_modify(|item| item.amount = item.amount.saturating_add(row.net))
        .or_insert(CashFlowItem {
            code,
            source_type: row.effective_source_type,
            category_name,
            amount: row.net,
        });
}

fn collect_non_zero(map: BTreeMap<String, CashFlowItem>) -> Vec<CashFlowItem> {
    map.into_values().filter(|item| item.amount != 0).collect()
}

fn sum_items(items: &[CashFlowItem]) -> i64 {
    items
        .iter()
        .fold(0_i64, |acc, item| acc.saturating_add(item.amount))
}

#[must_use]
pub fn build_cash_flow_report(
    from_date: Date,
    to_date: Date,
    fund_id: Option<Uuid>,
    opening_cash: i64,
    rows: &[RawCashFlowAggregate],
) -> CashFlowReport {
    let mut operating = BTreeMap::new();
    let mut financing = BTreeMap::new();
    let mut adjustments = BTreeMap::new();
    for row in rows {
        classify_cash_flow_row(row, &mut operating, &mut financing, &mut adjustments);
    }

    let operating_items = collect_non_zero(operating);
    let investing_items = Vec::new();
    let financing_items = collect_non_zero(financing);
    let adjustment_items = collect_non_zero(adjustments);
    let net_operating = sum_items(&operating_items);
    let net_investing = 0;
    let net_financing = sum_items(&financing_items);
    let net_adjustments = sum_items(&adjustment_items);
    let net_cash_change = net_operating
        .saturating_add(net_investing)
        .saturating_add(net_financing)
        .saturating_add(net_adjustments);
    let ending_cash = opening_cash.saturating_add(net_cash_change);

    CashFlowReport {
        from_date,
        to_date,
        fund_id,
        opening_cash,
        operating_items,
        investing_items,
        financing_items,
        adjustment_items,
        net_operating,
        net_investing,
        net_financing,
        net_adjustments,
        net_cash_change,
        ending_cash,
        is_reconciled: opening_cash.saturating_add(net_cash_change) == ending_cash,
    }
}

fn classify_cash_flow_row(
    row: &RawCashFlowAggregate,
    operating: &mut BTreeMap<String, CashFlowItem>,
    financing: &mut BTreeMap<String, CashFlowItem>,
    adjustments: &mut BTreeMap<String, CashFlowItem>,
) {
    if row.net == 0 {
        return;
    }
    let source_str = row.effective_source_type.as_str();
    match row.effective_source_type {
        JournalSourceType::SavingsDeposit | JournalSourceType::SavingsWithdrawal => {
            push_bucket(financing, source_str.to_owned(), None, row);
        }
        JournalSourceType::OpeningBalance
        | JournalSourceType::CashTransfer
        | JournalSourceType::FundTransfer => {
            push_bucket(adjustments, source_str.to_owned(), None, row);
        }
        _ => {
            let code = row.category_code.as_deref().unwrap_or(source_str);
            push_bucket(
                operating,
                format!("{source_str}:{code}"),
                row.category_name.clone(),
                row,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_operating_financing_adjustments_and_reconciles() {
        let from = jiff::civil::date(2026, 12, 1);
        let to = jiff::civil::date(2026, 12, 31);
        let cf = build_cash_flow_report(
            from,
            to,
            None,
            500_000,
            &[
                RawCashFlowAggregate {
                    effective_source_type: JournalSourceType::CashInflow,
                    category_id: None,
                    category_code: Some("UANG_SPP".to_owned()),
                    category_name: Some("Uang SPP".to_owned()),
                    net: 400_000,
                },
                RawCashFlowAggregate {
                    effective_source_type: JournalSourceType::CashOutflow,
                    category_id: None,
                    category_code: Some("TRANSPORT".to_owned()),
                    category_name: Some("Transport".to_owned()),
                    net: -150_000,
                },
                RawCashFlowAggregate {
                    effective_source_type: JournalSourceType::SavingsDeposit,
                    category_id: None,
                    category_code: None,
                    category_name: None,
                    net: 100_000,
                },
                RawCashFlowAggregate {
                    effective_source_type: JournalSourceType::OpeningBalance,
                    category_id: None,
                    category_code: None,
                    category_name: None,
                    net: 250_000,
                },
            ],
        );
        assert_eq!(cf.net_operating, 250_000);
        assert_eq!(
            cf.operating_items[0].category_name.as_deref(),
            Some("Uang SPP")
        );
        assert_eq!(
            cf.financing_items[0].source_type,
            JournalSourceType::SavingsDeposit
        );
        assert_eq!(cf.financing_items[0].category_name, None);
        assert_eq!(cf.net_investing, 0);
        assert_eq!(cf.investing_items, Vec::new());
        assert_eq!(cf.net_financing, 100_000);
        assert_eq!(cf.net_adjustments, 250_000);
        assert_eq!(cf.ending_cash, 1_100_000);
        assert!(cf.is_reconciled);
    }
}
