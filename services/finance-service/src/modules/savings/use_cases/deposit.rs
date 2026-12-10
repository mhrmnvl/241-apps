use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::refs::{load_savings_system_refs_tx, resolve_student_strict};
use super::write_savings_audit;
use crate::modules::ledger::{BalanceCheckMode, PostJournalInput, post_journal_tx};
use crate::modules::savings::domain::{
    SavingsContextInput, SavingsTransactionRow, ValidatedSavingsRefs,
    build_savings_deposit_journal_lines, validate_optional_note, validate_savings_deposit_context,
};
use crate::modules::savings::dto::{DepositSavingsRequest, StudentSavingsTransactionDto};
use crate::modules::savings::repo::{CreateSavingsTxRepoInput, writer};
use crate::shared::enums::{DocPrefix, JournalSourceType, SavingsTxType};
use crate::shared::money::assert_positive_rupiah;
use crate::state::FinanceState;

pub(in crate::modules::savings) async fn execute(
    state: &FinanceState,
    req: DepositSavingsRequest,
    actor_id: Uuid,
) -> Result<StudentSavingsTransactionDto, AppError> {
    assert_positive_rupiah(req.amount, "amount")?;
    let note = validate_optional_note(req.note.as_deref())?;
    let student = resolve_student_strict(state, req.user_id).await?;
    let label = student
        .full_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&student.nis);

    let created = execute_deposit_tx(state, &req, note, label, actor_id).await?;

    write_savings_audit(
        state,
        actor_id,
        "finance-savings.deposit",
        created.id,
        json!({
            "slipNumber": created.slip_number,
            "studentUserId": req.user_id,
            "type": created.tx_type,
            "transactionDate": created.transaction_date.to_string(),
            "amount": created.amount,
            "balanceAfter": created.balance_after,
            "journalEntryId": created.journal_entry_id,
        }),
    )
    .await;

    Ok(StudentSavingsTransactionDto::from(created))
}

async fn execute_deposit_tx(
    state: &FinanceState,
    req: &DepositSavingsRequest,
    note: Option<String>,
    student_label: &str,
    actor_id: Uuid,
) -> Result<SavingsTransactionRow, AppError> {
    let mut tx = state.pool.begin().await?;
    let account = writer::find_or_create_account_for_update_tx(&mut tx, req.user_id).await?;
    let refs = load_savings_system_refs_tx(&mut tx, req.cash_account_id).await?;
    let validated = validate_savings_deposit_context(SavingsContextInput {
        account: Some(account),
        cash_account: refs.cash_account,
        savings_fund: refs.savings_fund,
        savings_liability_account: refs.savings_liability_account,
        amount: req.amount,
    })?;

    let tx_id = Uuid::new_v4();
    let (journal_input, tx_type) =
        build_deposit_journal(tx_id, req, &validated, student_label, actor_id);
    let journal = post_journal_tx(&mut tx, journal_input).await?;
    let balance_after = validated
        .account
        .current_balance
        .checked_add(req.amount)
        .ok_or_else(|| AppError::bad_request("Saldo tabungan melebihi batas Rupiah"))?;

    let created = writer::record_transaction_and_recalculate_tx(
        &mut tx,
        &CreateSavingsTxRepoInput {
            id: tx_id,
            slip_number: journal.entry_number,
            savings_account_id: validated.account.id,
            transaction_date: req.transaction_date,
            tx_type,
            cash_account_id: validated.cash_account.id,
            amount: req.amount,
            balance_after,
            note,
            processed_by: actor_id,
            journal_entry_id: journal.id,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}

fn build_deposit_journal(
    tx_id: Uuid,
    req: &DepositSavingsRequest,
    validated: &ValidatedSavingsRefs,
    student_label: &str,
    actor_id: Uuid,
) -> (PostJournalInput, SavingsTxType) {
    let (prefix_label, source_type, tx_type) = if req.is_opening_balance {
        (
            "Saldo awal tabungan",
            JournalSourceType::OpeningBalance,
            SavingsTxType::OpeningBalance,
        )
    } else {
        (
            "Setoran tabungan",
            JournalSourceType::SavingsDeposit,
            SavingsTxType::Deposit,
        )
    };
    let description = format!("{prefix_label} ({student_label})");
    let lines = build_savings_deposit_journal_lines(
        validated.cash_account.coa_account_id,
        validated.savings_liability_account.id,
        validated.savings_fund.id,
        req.amount,
        &description,
    );
    (
        PostJournalInput {
            entry_date: req.transaction_date,
            description,
            source_type,
            source_id: Some(tx_id),
            source_ref: None,
            created_by: actor_id,
            entry_number: None,
            doc_prefix: Some(DocPrefix::Tab),
            lines,
            check_balances: BalanceCheckMode::None,
        },
        tx_type,
    )
}
