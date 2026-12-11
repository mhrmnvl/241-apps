use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::balances::{collect_touched_entities, verify_balance_sufficiency_tx};
use super::period_sequence::{
    acquire_advisory_locks_tx, next_document_number_tx, verify_open_period_tx,
};
use super::reader::{assert_no_active_source_ref_tx, load_account_rules_tx, to_validation_rules};
use super::types::{PostJournalInput, PostJournalLineInput, PostedJournal, PostedJournalLine};
use crate::shared::date::period_of_date;
use crate::shared::enums::{DocPrefix, JournalSourceType, JournalStatus};
use crate::shared::journal_validation::{JournalLineCandidate, validate_journal_lines};
use crate::shared::lock_keys::{build_ledger_lock_keys, source_ref_lock_key};

pub async fn post_journal_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: PostJournalInput,
) -> Result<PostedJournal, AppError> {
    let description = input.description.trim().to_owned();
    if description.is_empty() {
        return Err(AppError::bad_request("Deskripsi jurnal wajib diisi"));
    }
    let lines = normalize_lines(input.lines);
    let account_ids: Vec<Uuid> = lines.iter().map(|line| line.account_id).collect();
    let rules = load_account_rules_tx(tx, &account_ids, false).await?;
    validate_journal_lines(&lines, &to_validation_rules(&rules), false)?;

    let (cash_ids, fund_ids) = collect_touched_entities(&lines, &rules, &input.check_balances);
    let (year, month, _) = period_of_date(input.entry_date);
    let extra: Vec<String> = input
        .source_ref
        .as_deref()
        .map(source_ref_lock_key)
        .into_iter()
        .collect();
    let locks = build_ledger_lock_keys(Some((year, month)), &cash_ids, &fund_ids, &extra);
    acquire_advisory_locks_tx(tx, &locks).await?;
    verify_open_period_tx(tx, input.entry_date, false).await?;

    if let Some(ref source_ref) = input.source_ref {
        assert_no_active_source_ref_tx(tx, source_ref).await?;
    }
    verify_balance_sufficiency_tx(tx, &lines, &rules, &input.check_balances).await?;

    let entry_number = if let Some(num) = input.entry_number {
        num
    } else {
        let prefix = input.doc_prefix.unwrap_or(DocPrefix::Ju);
        next_document_number_tx(tx, prefix, input.entry_date).await?
    };
    insert_journal_entry_tx(
        tx,
        InsertJournalParams {
            entry_number,
            entry_date: input.entry_date,
            description,
            source_type: input.source_type,
            source_id: input.source_id,
            source_ref: input.source_ref,
            reverses_entry_id: None,
            created_by: input.created_by,
            lines,
        },
    )
    .await
}

pub(super) struct InsertJournalParams {
    pub entry_number: String,
    pub entry_date: Date,
    pub description: String,
    pub source_type: JournalSourceType,
    pub source_id: Option<Uuid>,
    pub source_ref: Option<String>,
    pub reverses_entry_id: Option<Uuid>,
    pub created_by: Uuid,
    pub lines: Vec<JournalLineCandidate>,
}

pub(super) async fn insert_journal_entry_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: InsertJournalParams,
) -> Result<PostedJournal, AppError> {
    let entry_id = Uuid::new_v4();
    let created_at: jiff_sqlx::Timestamp = sqlx::query_scalar(
        "INSERT INTO journal_entries \
         (id, entry_number, entry_date, description, source_type, source_id, source_ref, status, reverses_entry_id, created_by) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, 'POSTED', $8, $9) \
         RETURNING created_at",
    )
    .bind(entry_id)
    .bind(&params.entry_number)
    .bind(jiff_sqlx::Date::from(params.entry_date))
    .bind(&params.description)
    .bind(params.source_type.as_str())
    .bind(params.source_id)
    .bind(&params.source_ref)
    .bind(params.reverses_entry_id)
    .bind(params.created_by)
    .fetch_one(&mut **tx)
    .await
    .map_err(|err| map_insert_error(err, params.source_ref.as_deref()))?;

    let posted_lines = insert_journal_lines_tx(tx, entry_id, params.lines).await?;
    Ok(PostedJournal {
        id: entry_id,
        entry_number: params.entry_number,
        entry_date: params.entry_date,
        description: params.description,
        source_type: params.source_type,
        source_id: params.source_id,
        source_ref: params.source_ref,
        status: JournalStatus::Posted,
        reverses_entry_id: params.reverses_entry_id,
        reversed_by_entry_id: None,
        created_by: params.created_by,
        created_at: created_at.to_jiff(),
        lines: posted_lines,
    })
}

async fn insert_journal_lines_tx(
    tx: &mut Transaction<'_, Postgres>,
    entry_id: Uuid,
    lines: Vec<JournalLineCandidate>,
) -> Result<Vec<PostedJournalLine>, AppError> {
    let mut posted_lines = Vec::with_capacity(lines.len());
    for (idx, line) in lines.into_iter().enumerate() {
        let line_id = Uuid::new_v4();
        let line_order = i32::try_from(idx + 1)
            .map_err(|_| AppError::bad_request("Jumlah baris jurnal terlalu banyak"))?;
        sqlx::query(
            "INSERT INTO journal_lines \
             (id, journal_entry_id, line_order, account_id, fund_id, category_id, debit, credit, memo) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(line_id)
        .bind(entry_id)
        .bind(line_order)
        .bind(line.account_id)
        .bind(line.fund_id)
        .bind(line.category_id)
        .bind(line.debit)
        .bind(line.credit)
        .bind(&line.memo)
        .execute(&mut **tx)
        .await?;
        posted_lines.push(PostedJournalLine {
            id: line_id,
            line_order,
            account_id: line.account_id,
            fund_id: line.fund_id,
            category_id: line.category_id,
            debit: line.debit,
            credit: line.credit,
            memo: line.memo,
        });
    }
    Ok(posted_lines)
}

fn map_insert_error(err: sqlx::Error, source_ref: Option<&str>) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
        && let Some(reference) = source_ref
        && (db_err.constraint() == Some("journal_entries_source_ref_posted_key")
            || db_err
                .message()
                .contains("journal_entries_source_ref_posted_key"))
    {
        return AppError::conflict(
            "DUPLICATE_SOURCE_REF",
            format!("Jurnal dengan referensi {reference} sudah tercatat"),
        );
    }
    AppError::from(err)
}

fn normalize_lines(lines: Vec<PostJournalLineInput>) -> Vec<JournalLineCandidate> {
    lines
        .into_iter()
        .map(|line| JournalLineCandidate {
            account_id: line.account_id,
            fund_id: line.fund_id,
            category_id: line.category_id,
            debit: line.debit,
            credit: line.credit,
            memo: line
                .memo
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned),
        })
        .collect()
}
