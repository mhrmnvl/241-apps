use uuid::Uuid;

pub fn period_lock_key(year: i32, month: i32) -> String {
    format!("period:{year:04}-{month:02}")
}

pub fn cash_account_lock_key(cash_account_id: Uuid) -> String {
    format!("cash_account:{cash_account_id}")
}

pub fn fund_lock_key(fund_id: Uuid) -> String {
    format!("fund:{fund_id}")
}

pub fn journal_lock_key(journal_entry_id: Uuid) -> String {
    format!("journal:{journal_entry_id}")
}

pub fn source_ref_lock_key(source_ref: &str) -> String {
    format!("source_ref:{source_ref}")
}

pub fn monthly_bill_lock_key(
    payer_user_id: Uuid,
    fee_type_id: Uuid,
    year: i32,
    month: i32,
) -> String {
    format!("bill_monthly:{payer_user_id}:{fee_type_id}:{year:04}:{month:02}")
}

pub fn payroll_period_lock_key(year: i32, month: i32) -> String {
    format!("payroll:{year}:{month}")
}

pub fn budget_year_lock_key(academic_year_id: Uuid) -> String {
    format!("budget_year:{academic_year_id}")
}

pub fn budget_check_lock_key(budget_plan_id: Uuid, fund_id: Uuid, category_id: Uuid) -> String {
    format!("budget_check:{budget_plan_id}:{fund_id}:{category_id}")
}

pub fn cash_coa_alloc_lock_key() -> String {
    "coa:11xx_allocation".to_owned()
}

pub fn sort_lock_keys(keys: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut result: Vec<String> = keys.into_iter().filter(|key| !key.is_empty()).collect();
    result.sort();
    result.dedup();
    result
}

pub fn build_ledger_lock_keys(
    period: Option<(i32, i32)>,
    cash_account_ids: &[Uuid],
    fund_ids: &[Uuid],
    extra_keys: &[String],
) -> Vec<String> {
    let mut keys = Vec::with_capacity(
        usize::from(period.is_some()) + cash_account_ids.len() + fund_ids.len() + extra_keys.len(),
    );
    if let Some((year, month)) = period {
        keys.push(period_lock_key(year, month));
    }
    for &id in cash_account_ids {
        keys.push(cash_account_lock_key(id));
    }
    for &id in fund_ids {
        keys.push(fund_lock_key(id));
    }
    for key in extra_keys {
        keys.push(key.clone());
    }
    sort_lock_keys(keys)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_all_domain_advisory_lock_keys() {
        let a = Uuid::nil();
        let b = Uuid::max();
        assert_eq!(period_lock_key(2026, 4), "period:2026-04");
        assert_eq!(cash_account_lock_key(a), format!("cash_account:{a}"));
        assert_eq!(fund_lock_key(a), format!("fund:{a}"));
        assert_eq!(journal_lock_key(a), format!("journal:{a}"));
        assert_eq!(
            source_ref_lock_key("PAYROLL_RUN:1"),
            "source_ref:PAYROLL_RUN:1"
        );
        assert_eq!(
            monthly_bill_lock_key(a, b, 2026, 7),
            format!("bill_monthly:{a}:{b}:2026:07")
        );
        assert_eq!(payroll_period_lock_key(2026, 11), "payroll:2026:11");
        assert_eq!(budget_year_lock_key(a), format!("budget_year:{a}"));
        assert_eq!(
            budget_check_lock_key(a, b, a),
            format!("budget_check:{a}:{b}:{a}")
        );
        assert_eq!(cash_coa_alloc_lock_key(), "coa:11xx_allocation");
    }

    #[test]
    fn sorts_deduplicates_and_drops_empty_lock_keys() {
        let cash = Uuid::nil();
        let fund = Uuid::max();
        let keys = build_ledger_lock_keys(
            Some((2026, 12)),
            &[cash, cash],
            &[fund],
            &[String::new(), "source_ref:abc".to_owned()],
        );
        assert_eq!(
            keys,
            vec![
                format!("cash_account:{cash}"),
                format!("fund:{fund}"),
                "period:2026-12".to_owned(),
                "source_ref:abc".to_owned(),
            ]
        );
    }
}
