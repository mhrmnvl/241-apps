use std::collections::HashMap;

use chrono::NaiveDate;
use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::balances::{collect_touched_entities, verify_balance_sufficiency_tx};
use super::period_sequence::{
    acquire_advisory_locks_tx, next_document_number_tx, verify_open_period_tx,
};
use super::reader::{load_account_rules_tx, load_entry_with_lines_tx, to_validation_rules};
use super::types::{
    AccountRuleWithCash, BalanceCheckMode, PostedJournal, PostedJournalLine, ReverseJournalInput,
};
use super::writer::{InsertJournalParams, insert_journal_entry_tx};
use crate::shared::date::period_of_date;
use crate::shared::enums::{DocPrefix, JournalSourceType};
use crate::shared::journal_validation::{JournalLineCandidate, validate_journal_lines};
use crate::shared::lock_keys::{build_ledger_lock_keys, journal_lock_key, period_lock_key};

pub async fn reverse_journal_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: ReverseJournalInput,
) -> Result<PostedJournal, AppError> {
    let original = load_entry_with_lines_tx(tx, input.journal_entry_id).await?;
    let account_ids: Vec<Uuid> = original.lines.iter().map(|l| l.account_id).collect();
    let rules = load_account_rules_tx(tx, &account_ids, true).await?;
    let reversal_date = input.reversal_date.unwrap_or(original.entry_date);
    let reversed_lines = build_reversed_lines(&original.lines);
    validate_journal_lines(&reversed_lines, &to_validation_rules(&rules), true)?;

    lock_and_verify_reversal_tx(
        tx,
        &original,
        reversal_date,
        &reversed_lines,
        &rules,
        input.check_balances,
    )
    .await?;

    let entry_number = next_document_number_tx(tx, DocPrefix::Ju, reversal_date).await?;
    let description = input
        .description
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map_or_else(
            || format!("Pembalikan {}", original.entry_number),
            str::to_owned,
        );
    let reversal = insert_journal_entry_tx(
        tx,
        InsertJournalParams {
            entry_number,
            entry_date: reversal_date,
            description,
            source_type: JournalSourceType::Reversal,
            source_id: original.source_id,
            source_ref: None,
            reverses_entry_id: Some(original.id),
            created_by: input.reversed_by,
            lines: reversed_lines,
        },
    )
    .await?;

    sqlx::query(
        "UPDATE journal_entries SET status = 'REVERSED', reversed_by_entry_id = $1 WHERE id = $2",
    )
    .bind(reversal.id)
    .bind(original.id)
    .execute(&mut **tx)
    .await?;
    Ok(reversal)
}

async fn lock_and_verify_reversal_tx(
    tx: &mut Transaction<'_, Postgres>,
    original: &PostedJournal,
    reversal_date: NaiveDate,
    reversed_lines: &[JournalLineCandidate],
    rules: &HashMap<Uuid, AccountRuleWithCash>,
    check_balances: bool,
) -> Result<(), AppError> {
    let (cash_ids, fund_ids) =
        collect_touched_entities(reversed_lines, rules, &BalanceCheckMode::Auto);
    let (orig_y, orig_m, orig_key) = period_of_date(original.entry_date);
    let (rev_y, rev_m, rev_key) = period_of_date(reversal_date);
    let locks = build_ledger_lock_keys(
        None,
        &cash_ids,
        &fund_ids,
        &[
            journal_lock_key(original.id),
            period_lock_key(orig_y, orig_m),
            period_lock_key(rev_y, rev_m),
        ],
    );
    acquire_advisory_locks_tx(tx, &locks).await?;
    assert_reversible_entry_tx(tx, original.id).await?;
    verify_open_period_tx(tx, original.entry_date, false).await?;
    if rev_key != orig_key {
        verify_open_period_tx(tx, reversal_date, false).await?;
    }
    if check_balances {
        verify_balance_sufficiency_tx(tx, reversed_lines, rules, &BalanceCheckMode::Auto).await?;
    }
    Ok(())
}

async fn assert_reversible_entry_tx(
    tx: &mut Transaction<'_, Postgres>,
    journal_entry_id: Uuid,
) -> Result<(), AppError> {
    let row: Option<(String, String)> =
        sqlx::query_as("SELECT status, source_type FROM journal_entries WHERE id = $1")
            .bind(journal_entry_id)
            .fetch_optional(&mut **tx)
            .await?;
    let Some((status, source_type)) = row else {
        return Err(AppError::not_found("Entri jurnal tidak ditemukan"));
    };
    if status == "REVERSED" {
        return Err(AppError::Conflict {
            code: None,
            message: "Entri jurnal sudah dibalik sebelumnya".to_owned(),
        });
    }
    if source_type == "REVERSAL" {
        return Err(AppError::Conflict {
            code: None,
            message: "Entri jurnal pembalik tidak dapat dibalik kembali".to_owned(),
        });
    }
    Ok(())
}

fn build_reversed_lines(lines: &[PostedJournalLine]) -> Vec<JournalLineCandidate> {
    lines
        .iter()
        .map(|line| JournalLineCandidate {
            account_id: line.account_id,
            fund_id: line.fund_id,
            category_id: line.category_id,
            debit: line.credit,
            credit: line.debit,
            memo: line.memo.clone(),
        })
        .collect()
}
