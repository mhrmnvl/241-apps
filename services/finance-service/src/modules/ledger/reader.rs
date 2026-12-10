use std::collections::{HashMap, HashSet};

use chrono::{DateTime, NaiveDate, Utc};
use platform_core::error::AppError;
use sqlx::{FromRow, Postgres, Transaction};
use uuid::Uuid;

use super::types::{AccountRuleWithCash, PostedJournal, PostedJournalLine};
use crate::shared::enums::{JournalSourceType, JournalStatus};
use crate::shared::journal_validation::JournalAccountRule;

#[derive(FromRow)]
struct AccountRuleRow {
    id: Uuid,
    is_posting: bool,
    is_active: bool,
    cash_account_id: Option<Uuid>,
}

#[derive(FromRow)]
struct EntryRow {
    id: Uuid,
    entry_number: String,
    entry_date: NaiveDate,
    description: String,
    source_type: String,
    source_id: Option<Uuid>,
    source_ref: Option<String>,
    status: String,
    reverses_entry_id: Option<Uuid>,
    reversed_by_entry_id: Option<Uuid>,
    created_by: Uuid,
    created_at: DateTime<Utc>,
}

#[derive(FromRow)]
struct LineRow {
    id: Uuid,
    line_order: i32,
    account_id: Uuid,
    fund_id: Option<Uuid>,
    category_id: Option<Uuid>,
    debit: i64,
    credit: i64,
    memo: Option<String>,
}

pub(super) async fn load_account_rules_tx(
    tx: &mut Transaction<'_, Postgres>,
    account_ids: &[Uuid],
    include_inactive_or_deleted: bool,
) -> Result<HashMap<Uuid, AccountRuleWithCash>, AppError> {
    let unique: Vec<Uuid> = account_ids
        .iter()
        .copied()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    if unique.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<AccountRuleRow> = sqlx::query_as(
        "SELECT a.id, a.is_posting, a.is_active, \
                CASE WHEN $2 OR ca.deleted_at IS NULL THEN ca.id ELSE NULL END AS cash_account_id \
         FROM accounts a \
         LEFT JOIN cash_accounts ca ON ca.coa_account_id = a.id \
         WHERE a.id = ANY($1) AND ($2 OR a.deleted_at IS NULL)",
    )
    .bind(&unique)
    .bind(include_inactive_or_deleted)
    .fetch_all(&mut **tx)
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| {
            (
                row.id,
                AccountRuleWithCash {
                    id: row.id,
                    is_posting: row.is_posting,
                    is_active: row.is_active,
                    cash_account_id: row.cash_account_id,
                },
            )
        })
        .collect())
}

pub(super) fn to_validation_rules(
    rules: &HashMap<Uuid, AccountRuleWithCash>,
) -> HashMap<Uuid, JournalAccountRule> {
    rules
        .iter()
        .map(|(&id, rule)| {
            (
                id,
                JournalAccountRule {
                    id: rule.id,
                    is_posting: rule.is_posting,
                    is_active: rule.is_active,
                    is_cash_account_coa: rule.cash_account_id.is_some(),
                },
            )
        })
        .collect()
}

pub(super) async fn assert_no_active_source_ref_tx(
    tx: &mut Transaction<'_, Postgres>,
    source_ref: &str,
) -> Result<(), AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM journal_entries WHERE source_ref = $1 AND status = 'POSTED')",
    )
    .bind(source_ref)
    .fetch_one(&mut **tx)
    .await?;
    if exists {
        return Err(AppError::conflict(
            "DUPLICATE_SOURCE_REF",
            format!("Jurnal dengan referensi {source_ref} sudah tercatat"),
        ));
    }
    Ok(())
}

pub(super) async fn load_entry_with_lines_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<PostedJournal, AppError> {
    let entry: EntryRow = sqlx::query_as(
        "SELECT id, entry_number, entry_date, description, source_type, source_id, source_ref, \
                status, reverses_entry_id, reversed_by_entry_id, created_by, created_at \
         FROM journal_entries WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or_else(|| AppError::not_found("Entri jurnal tidak ditemukan"))?;

    let line_rows: Vec<LineRow> = sqlx::query_as(
        "SELECT id, line_order, account_id, fund_id, category_id, debit, credit, memo \
         FROM journal_lines WHERE journal_entry_id = $1 ORDER BY line_order ASC",
    )
    .bind(id)
    .fetch_all(&mut **tx)
    .await?;

    map_entry_row(entry, line_rows)
}

fn map_entry_row(entry: EntryRow, line_rows: Vec<LineRow>) -> Result<PostedJournal, AppError> {
    let source_type: JournalSourceType = entry
        .source_type
        .parse()
        .map_err(|err| AppError::internal(format!("invalid journal source_type: {err}")))?;
    let status: JournalStatus = entry
        .status
        .parse()
        .map_err(|err| AppError::internal(format!("invalid journal status: {err}")))?;
    let lines = line_rows
        .into_iter()
        .map(|l| PostedJournalLine {
            id: l.id,
            line_order: l.line_order,
            account_id: l.account_id,
            fund_id: l.fund_id,
            category_id: l.category_id,
            debit: l.debit,
            credit: l.credit,
            memo: l.memo,
        })
        .collect();
    Ok(PostedJournal {
        id: entry.id,
        entry_number: entry.entry_number,
        entry_date: entry.entry_date,
        description: entry.description,
        source_type,
        source_id: entry.source_id,
        source_ref: entry.source_ref,
        status,
        reverses_entry_id: entry.reverses_entry_id,
        reversed_by_entry_id: entry.reversed_by_entry_id,
        created_by: entry.created_by,
        created_at: entry.created_at,
        lines,
    })
}
