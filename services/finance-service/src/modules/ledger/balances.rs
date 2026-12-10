use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use sqlx::{FromRow, PgExecutor, Postgres, Transaction};
use uuid::Uuid;

use super::types::{AccountRuleWithCash, BalanceCheckMode, BalancesSnapshot};
use crate::shared::journal_validation::JournalLineCandidate;

#[derive(FromRow)]
struct BalanceRow {
    kind: String,
    entity_id: Uuid,
    balance: i64,
}

pub(super) fn collect_touched_entities(
    lines: &[JournalLineCandidate],
    rules: &HashMap<Uuid, AccountRuleWithCash>,
    mode: &BalanceCheckMode,
) -> (Vec<Uuid>, Vec<Uuid>) {
    let mut cash_ids = HashSet::new();
    let mut fund_ids = HashSet::new();
    for line in lines {
        if let Some(cash_id) = rules.get(&line.account_id).and_then(|r| r.cash_account_id) {
            cash_ids.insert(cash_id);
            if let Some(fid) = line.fund_id {
                fund_ids.insert(fid);
            }
        }
    }
    if let BalanceCheckMode::Explicit {
        cash_account_ids,
        fund_ids: explicit_funds,
    } = mode
    {
        cash_ids.extend(cash_account_ids.iter().copied());
        fund_ids.extend(explicit_funds.iter().copied());
    }
    (
        cash_ids.into_iter().collect(),
        fund_ids.into_iter().collect(),
    )
}

fn unique_uuids(ids: &[Uuid]) -> Vec<Uuid> {
    ids.iter()
        .copied()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect()
}

pub async fn read_balances_snapshot<'e, E>(
    executor: E,
    cash_account_ids: &[Uuid],
    fund_ids: &[Uuid],
) -> Result<BalancesSnapshot, AppError>
where
    E: PgExecutor<'e>,
{
    let unique_cash = unique_uuids(cash_account_ids);
    let unique_funds = unique_uuids(fund_ids);
    let mut cash_balances: HashMap<Uuid, i64> = unique_cash.iter().map(|&id| (id, 0)).collect();
    let mut fund_balances: HashMap<Uuid, i64> = unique_funds.iter().map(|&id| (id, 0)).collect();
    if unique_cash.is_empty() && unique_funds.is_empty() {
        return Ok(BalancesSnapshot {
            cash_account_balances: cash_balances,
            fund_cash_balances: fund_balances,
        });
    }
    let rows: Vec<BalanceRow> = sqlx::query_as(
        "SELECT 'CASH' AS kind, ca.id AS entity_id, \
                COALESCE(SUM(jl.debit - jl.credit), 0)::BIGINT AS balance \
         FROM cash_accounts ca \
         LEFT JOIN journal_lines jl ON jl.account_id = ca.coa_account_id \
         WHERE ca.id = ANY($1) \
         GROUP BY ca.id \
         UNION ALL \
         SELECT 'FUND' AS kind, f.id AS entity_id, \
                COALESCE(SUM(jl.debit - jl.credit), 0)::BIGINT AS balance \
         FROM funds f \
         LEFT JOIN journal_lines jl ON jl.fund_id = f.id \
           AND EXISTS (SELECT 1 FROM cash_accounts ca WHERE ca.coa_account_id = jl.account_id) \
         WHERE f.id = ANY($2) \
         GROUP BY f.id",
    )
    .bind(&unique_cash)
    .bind(&unique_funds)
    .fetch_all(executor)
    .await?;

    for row in rows {
        if row.kind == "CASH" {
            cash_balances.insert(row.entity_id, row.balance);
        } else {
            fund_balances.insert(row.entity_id, row.balance);
        }
    }
    Ok(BalancesSnapshot {
        cash_account_balances: cash_balances,
        fund_cash_balances: fund_balances,
    })
}

pub(super) async fn verify_balance_sufficiency_tx(
    tx: &mut Transaction<'_, Postgres>,
    lines: &[JournalLineCandidate],
    rules: &HashMap<Uuid, AccountRuleWithCash>,
    mode: &BalanceCheckMode,
) -> Result<(), AppError> {
    if matches!(mode, BalanceCheckMode::None) {
        return Ok(());
    }
    let (cash_deltas, fund_deltas) = compute_cash_deltas(lines, rules);
    let (target_cash, target_funds) = select_balance_targets(mode, &cash_deltas, &fund_deltas);
    if target_cash.is_empty() && target_funds.is_empty() {
        return Ok(());
    }
    let snap = read_balances_snapshot(&mut **tx, &target_cash, &target_funds).await?;
    assert_non_negative(
        &target_cash,
        &snap.cash_account_balances,
        &cash_deltas,
        "Saldo akun kas tidak mencukupi",
    )?;
    assert_non_negative(
        &target_funds,
        &snap.fund_cash_balances,
        &fund_deltas,
        "Saldo kas dana tidak mencukupi",
    )
}

fn assert_non_negative(
    targets: &[Uuid],
    balances: &HashMap<Uuid, i64>,
    deltas: &HashMap<Uuid, i128>,
    message: &str,
) -> Result<(), AppError> {
    for id in targets {
        let cur = i128::from(balances.get(id).copied().unwrap_or(0));
        let delta = deltas.get(id).copied().unwrap_or(0);
        if cur + delta < 0 {
            return Err(AppError::conflict("INSUFFICIENT_BALANCE", message));
        }
    }
    Ok(())
}

fn compute_cash_deltas(
    lines: &[JournalLineCandidate],
    rules: &HashMap<Uuid, AccountRuleWithCash>,
) -> (HashMap<Uuid, i128>, HashMap<Uuid, i128>) {
    let mut cash_deltas: HashMap<Uuid, i128> = HashMap::new();
    let mut fund_deltas: HashMap<Uuid, i128> = HashMap::new();
    for line in lines {
        let Some(cash_id) = rules.get(&line.account_id).and_then(|r| r.cash_account_id) else {
            continue;
        };
        let delta = i128::from(line.debit) - i128::from(line.credit);
        *cash_deltas.entry(cash_id).or_insert(0) += delta;
        if let Some(fid) = line.fund_id {
            *fund_deltas.entry(fid).or_insert(0) += delta;
        }
    }
    (cash_deltas, fund_deltas)
}

fn select_balance_targets(
    mode: &BalanceCheckMode,
    cash_deltas: &HashMap<Uuid, i128>,
    fund_deltas: &HashMap<Uuid, i128>,
) -> (Vec<Uuid>, Vec<Uuid>) {
    match mode {
        BalanceCheckMode::None => (Vec::new(), Vec::new()),
        BalanceCheckMode::Auto => (
            cash_deltas
                .iter()
                .filter(|&(_, &d)| d < 0)
                .map(|(&id, _)| id)
                .collect(),
            fund_deltas
                .iter()
                .filter(|&(_, &d)| d < 0)
                .map(|(&id, _)| id)
                .collect(),
        ),
        BalanceCheckMode::Explicit {
            cash_account_ids,
            fund_ids,
        } => (cash_account_ids.clone(), fund_ids.clone()),
    }
}
