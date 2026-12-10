use platform_core::error::AppError;
use uuid::Uuid;

use super::{PostedSavingsTxEntry, RunningBalanceChange, RunningBalanceResult};
use crate::modules::ledger::PostJournalLineInput;
use crate::shared::enums::SavingsTxType;

pub fn build_savings_deposit_journal_lines(
    cash_coa_account_id: Uuid,
    savings_liability_coa_id: Uuid,
    savings_fund_id: Uuid,
    amount: i64,
    memo: &str,
) -> Vec<PostJournalLineInput> {
    vec![
        PostJournalLineInput {
            account_id: cash_coa_account_id,
            fund_id: Some(savings_fund_id),
            category_id: None,
            debit: amount,
            credit: 0,
            memo: Some(memo.to_owned()),
        },
        PostJournalLineInput {
            account_id: savings_liability_coa_id,
            fund_id: Some(savings_fund_id),
            category_id: None,
            debit: 0,
            credit: amount,
            memo: Some(memo.to_owned()),
        },
    ]
}

pub fn build_savings_withdrawal_journal_lines(
    cash_coa_account_id: Uuid,
    savings_liability_coa_id: Uuid,
    savings_fund_id: Uuid,
    amount: i64,
    memo: &str,
) -> Vec<PostJournalLineInput> {
    vec![
        PostJournalLineInput {
            account_id: savings_liability_coa_id,
            fund_id: Some(savings_fund_id),
            category_id: None,
            debit: amount,
            credit: 0,
            memo: Some(memo.to_owned()),
        },
        PostJournalLineInput {
            account_id: cash_coa_account_id,
            fund_id: Some(savings_fund_id),
            category_id: None,
            debit: 0,
            credit: amount,
            memo: Some(memo.to_owned()),
        },
    ]
}

pub fn compute_savings_running_balances(
    posted_transactions: &[PostedSavingsTxEntry],
) -> Result<RunningBalanceResult, AppError> {
    let mut running = 0_i64;
    let mut changed_updates = Vec::new();
    for tx in posted_transactions {
        let delta = match tx.tx_type {
            SavingsTxType::Withdrawal => -tx.amount,
            SavingsTxType::Deposit | SavingsTxType::OpeningBalance => tx.amount,
        };
        running = running
            .checked_add(delta)
            .ok_or_else(|| AppError::bad_request("Saldo tabungan melebihi batas Rupiah"))?;
        if running < 0 {
            return Err(AppError::conflict(
                "INSUFFICIENT_SAVINGS_BALANCE",
                "Pembatalan transaksi menyebabkan saldo tabungan negatif pada riwayat transaksi berikutnya",
            ));
        }
        if tx.balance_after != running {
            changed_updates.push(RunningBalanceChange {
                id: tx.id,
                balance_after: running,
            });
        }
    }
    Ok(RunningBalanceResult {
        changed_updates,
        final_balance: running,
    })
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn running_balance_rejects_intermediate_negative_even_if_final_non_negative() -> TestResult {
        let entries = vec![
            PostedSavingsTxEntry {
                id: Uuid::new_v4(),
                tx_type: SavingsTxType::Withdrawal,
                amount: 80_000,
                balance_after: 20_000,
            },
            PostedSavingsTxEntry {
                id: Uuid::new_v4(),
                tx_type: SavingsTxType::Deposit,
                amount: 100_000,
                balance_after: 120_000,
            },
        ];
        let err = compute_savings_running_balances(&entries)
            .err()
            .ok_or("expected negative balance error")?;
        assert_eq!(err.status_code(), StatusCode::CONFLICT);
        Ok(())
    }

    #[test]
    fn running_balance_recomputes_only_changed_rows() -> TestResult {
        let id1 = Uuid::new_v4();
        let id2 = Uuid::new_v4();
        let entries = vec![
            PostedSavingsTxEntry {
                id: id1,
                tx_type: SavingsTxType::OpeningBalance,
                amount: 50_000,
                balance_after: 50_000,
            },
            PostedSavingsTxEntry {
                id: id2,
                tx_type: SavingsTxType::Deposit,
                amount: 100_000,
                balance_after: 100_000,
            },
        ];
        let result = compute_savings_running_balances(&entries)?;
        assert_eq!(result.final_balance, 150_000);
        assert_eq!(result.changed_updates.len(), 1);
        assert_eq!(result.changed_updates[0].id, id2);
        assert_eq!(result.changed_updates[0].balance_after, 150_000);
        Ok(())
    }
}
