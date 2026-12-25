use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::refs::{load_savings_system_refs_tx, resolve_student_strict};
use super::write_savings_audit;
use crate::modules::ledger::{BalanceCheckMode, PostJournalInput, post_journal_tx};
use crate::modules::savings::domain::{
    SavingsContextInput, SavingsTransactionRow, ValidatedSavingsRefs,
    build_savings_withdrawal_journal_lines, validate_optional_note,
    validate_savings_withdrawal_context,
};
use crate::modules::savings::dto::{StudentSavingsTransactionDto, WithdrawSavingsRequest};
use crate::modules::savings::repo::{CreateSavingsTxRepoInput, reader, writer};
use crate::shared::enums::{DocPrefix, JournalSourceType, SavingsTxType};
use crate::shared::money::assert_positive_rupiah;
use crate::state::FinanceState;

pub(in crate::modules::savings) async fn execute(
    state: &FinanceState,
    req: WithdrawSavingsRequest,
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

    let created = execute_withdraw_tx(state, &req, note, label, actor_id).await?;

    write_savings_audit(
        state,
        actor_id,
        "finance-savings.withdraw",
        created.id,
        json!({
            "slipNumber": created.slip_number,
            "studentUserId": req.user_id,
            "transactionDate": created.transaction_date.to_string(),
            "amount": created.amount,
            "balanceAfter": created.balance_after,
            "journalEntryId": created.journal_entry_id,
        }),
    )
    .await;

    Ok(StudentSavingsTransactionDto::from(created))
}

async fn execute_withdraw_tx(
    state: &FinanceState,
    req: &WithdrawSavingsRequest,
    note: Option<String>,
    student_label: &str,
    actor_id: Uuid,
) -> Result<SavingsTransactionRow, AppError> {
    let mut tx = state.pool.begin().await?;
    let account = reader::find_account_by_user_id_for_update_tx(&mut tx, req.user_id).await?;
    let refs = load_savings_system_refs_tx(&mut tx, req.cash_account_id).await?;
    let validated = validate_savings_withdrawal_context(SavingsContextInput {
        account,
        cash_account: refs.cash_account,
        savings_fund: refs.savings_fund,
        savings_liability_account: refs.savings_liability_account,
        amount: req.amount,
    })?;

    let tx_id = Uuid::new_v4();
    let journal_input = build_withdraw_journal(tx_id, req, &validated, student_label, actor_id);
    let journal = post_journal_tx(&mut tx, journal_input).await?;

    let created = writer::record_transaction_and_recalculate_tx(
        &mut tx,
        &CreateSavingsTxRepoInput {
            id: tx_id,
            slip_number: journal.entry_number,
            savings_account_id: validated.account.id,
            transaction_date: req.transaction_date,
            tx_type: SavingsTxType::Withdrawal,
            cash_account_id: validated.cash_account.id,
            amount: req.amount,
            balance_after: validated.account.current_balance - req.amount,
            note,
            processed_by_id: actor_id,
            journal_entry_id: journal.id,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}

fn build_withdraw_journal(
    tx_id: Uuid,
    req: &WithdrawSavingsRequest,
    validated: &ValidatedSavingsRefs,
    student_label: &str,
    actor_id: Uuid,
) -> PostJournalInput {
    let description = format!("Penarikan tabungan ({student_label})");
    let lines = build_savings_withdrawal_journal_lines(
        validated.cash_account.coa_account_id,
        validated.savings_liability_account.id,
        validated.savings_fund.id,
        req.amount,
        &description,
    );
    PostJournalInput {
        entry_date: req.transaction_date,
        description,
        source_type: JournalSourceType::SavingsWithdrawal,
        source_id: Some(tx_id),
        source_ref: None,
        created_by_id: actor_id,
        entry_number: None,
        doc_prefix: Some(DocPrefix::Tab),
        lines,
        check_balances: BalanceCheckMode::Auto,
    }
}
