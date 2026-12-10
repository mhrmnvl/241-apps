use std::collections::HashSet;

use chrono::NaiveDate;
use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::json;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::journals::domain::{
    OpeningBalanceBucket, OpeningLineCandidate, build_opening_offset_lines,
    compute_opening_buckets, normalize_memo, validate_description, validate_opening_line_amounts,
    validate_opening_references,
};
use crate::modules::journals::dto::{JournalEntryDto, PostOpeningBalanceRequest};
use crate::modules::journals::repo::writer::{
    find_account_id_by_code_tx, load_accounts_by_ids_tx, load_funds_by_ids_tx,
};
use crate::modules::ledger::{
    BalanceCheckMode, PostJournalInput, PostJournalLineInput, PostedJournal, post_journal_tx,
};
use crate::shared::enums::{DocPrefix, FundRestriction, JournalSourceType};
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    request: PostOpeningBalanceRequest,
    actor_id: Uuid,
) -> Result<JournalEntryDto, AppError> {
    let description = validate_description(&request.description)?;
    let mut candidates = Vec::with_capacity(request.lines.len());
    for line in request.lines {
        candidates.push(OpeningLineCandidate {
            account_id: line.account_id,
            fund_id: line.fund_id,
            debit: line.debit,
            credit: line.credit,
            memo: normalize_memo(line.memo.as_deref())?,
        });
    }
    validate_opening_line_amounts(&candidates)?;

    let posted =
        post_opening_tx(state, request.entry_date, description, candidates, actor_id).await?;

    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_id.to_string()),
            action: "finance-journals.post-opening-balance".to_owned(),
            resource: "finance-journals".to_owned(),
            resource_id: Some(posted.id.to_string()),
            metadata: Some(json!({
                "entryNumber": posted.entry_number,
                "sourceType": posted.source_type,
                "entryDate": posted.entry_date.format("%Y-%m-%d").to_string(),
            })),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;

    Ok(JournalEntryDto::from(posted))
}

async fn post_opening_tx(
    state: &FinanceState,
    entry_date: NaiveDate,
    description: String,
    candidates: Vec<OpeningLineCandidate>,
    actor_id: Uuid,
) -> Result<PostedJournal, AppError> {
    let account_ids: Vec<Uuid> = candidates
        .iter()
        .map(|l| l.account_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let fund_ids: Vec<Uuid> = candidates
        .iter()
        .filter_map(|l| l.fund_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();

    let mut tx = state.pool.begin().await?;
    let accounts = load_accounts_by_ids_tx(&mut tx, &account_ids).await?;
    let funds = load_funds_by_ids_tx(&mut tx, &fund_ids).await?;
    validate_opening_references(&candidates, &accounts, &funds)?;

    let buckets = compute_opening_buckets(&candidates, &funds);
    let (unrestricted_id, restricted_id) = resolve_equity_accounts_tx(&mut tx, &buckets).await?;
    let offsets = build_opening_offset_lines(&buckets, unrestricted_id, restricted_id)?;
    let all_lines = combine_opening_lines(candidates, offsets);

    let posted = post_journal_tx(
        &mut tx,
        PostJournalInput {
            entry_date,
            description,
            source_type: JournalSourceType::OpeningBalance,
            source_id: None,
            source_ref: None,
            created_by: actor_id,
            entry_number: None,
            doc_prefix: Some(DocPrefix::Ju),
            lines: all_lines,
            check_balances: BalanceCheckMode::Auto,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(posted)
}

async fn resolve_equity_accounts_tx(
    tx: &mut Transaction<'_, Postgres>,
    buckets: &[OpeningBalanceBucket],
) -> Result<(Option<Uuid>, Option<Uuid>), AppError> {
    let unrestricted_id = if buckets
        .iter()
        .any(|b| b.restriction == FundRestriction::Unrestricted)
    {
        find_account_id_by_code_tx(tx, "3101").await?
    } else {
        None
    };
    let restricted_id = if buckets
        .iter()
        .any(|b| b.restriction == FundRestriction::Restricted)
    {
        find_account_id_by_code_tx(tx, "3201").await?
    } else {
        None
    };
    Ok((unrestricted_id, restricted_id))
}

fn combine_opening_lines(
    candidates: Vec<OpeningLineCandidate>,
    offsets: Vec<PostJournalLineInput>,
) -> Vec<PostJournalLineInput> {
    let mut all_lines: Vec<PostJournalLineInput> = candidates
        .into_iter()
        .map(|c| PostJournalLineInput {
            account_id: c.account_id,
            fund_id: c.fund_id,
            category_id: None,
            debit: c.debit,
            credit: c.credit,
            memo: c.memo,
        })
        .collect();
    all_lines.extend(offsets);
    all_lines
}
