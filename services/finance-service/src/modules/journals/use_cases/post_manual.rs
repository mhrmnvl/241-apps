use std::collections::HashSet;

use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::json;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::journals::domain::{normalize_memo, validate_description};
use crate::modules::journals::dto::{JournalEntryDto, PostManualJournalRequest};
use crate::modules::journals::repo::writer::{load_categories_by_ids_tx, load_funds_by_ids_tx};
use crate::modules::ledger::{
    BalanceCheckMode, PostJournalInput, PostJournalLineInput, PostedJournal, post_journal_tx,
};
use crate::shared::enums::{DocPrefix, JournalSourceType};
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    request: PostManualJournalRequest,
    actor_id: Uuid,
) -> Result<JournalEntryDto, AppError> {
    let description = validate_description(&request.description)?;
    if request.lines.len() < 2 {
        return Err(AppError::bad_request_code(
            "UNBALANCED_JOURNAL",
            "Jurnal harus memiliki minimal 2 baris",
        ));
    }

    let mut lines = Vec::with_capacity(request.lines.len());
    for line in request.lines {
        lines.push(PostJournalLineInput {
            account_id: line.account_id,
            fund_id: line.fund_id,
            category_id: line.category_id,
            debit: line.debit,
            credit: line.credit,
            memo: normalize_memo(line.memo.as_deref())?,
        });
    }

    let mut tx = state.pool.begin().await?;
    validate_funds_tx(&mut tx, &lines).await?;
    validate_categories_tx(&mut tx, &lines).await?;
    let posted = post_journal_tx(
        &mut tx,
        PostJournalInput {
            entry_date: request.entry_date,
            description,
            source_type: JournalSourceType::ManualAdjustment,
            source_id: None,
            source_ref: None,
            created_by: actor_id,
            entry_number: None,
            doc_prefix: Some(DocPrefix::Ju),
            lines,
            check_balances: BalanceCheckMode::Auto,
        },
    )
    .await?;
    tx.commit().await?;

    write_manual_audit(state, actor_id, &posted).await;
    Ok(JournalEntryDto::from(posted))
}

async fn write_manual_audit(state: &FinanceState, actor_id: Uuid, posted: &PostedJournal) {
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_id.to_string()),
            action: "finance-journals.post-manual".to_owned(),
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
}

async fn validate_funds_tx(
    tx: &mut Transaction<'_, Postgres>,
    lines: &[PostJournalLineInput],
) -> Result<(), AppError> {
    let fund_ids: Vec<Uuid> = lines
        .iter()
        .filter_map(|l| l.fund_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    if fund_ids.is_empty() {
        return Ok(());
    }
    let funds = load_funds_by_ids_tx(tx, &fund_ids).await?;
    for id in &fund_ids {
        let fund = funds
            .get(id)
            .ok_or_else(|| AppError::not_found("Dana tidak ditemukan"))?;
        if !fund.is_active {
            return Err(AppError::bad_request(format!(
                "Dana {} tidak aktif",
                fund.code
            )));
        }
    }
    Ok(())
}

async fn validate_categories_tx(
    tx: &mut Transaction<'_, Postgres>,
    lines: &[PostJournalLineInput],
) -> Result<(), AppError> {
    let cat_ids: Vec<Uuid> = lines
        .iter()
        .filter_map(|l| l.category_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    if cat_ids.is_empty() {
        return Ok(());
    }
    let categories = load_categories_by_ids_tx(tx, &cat_ids).await?;
    for line in lines {
        let Some(cat_id) = line.category_id else {
            continue;
        };
        let cat = categories
            .get(&cat_id)
            .ok_or_else(|| AppError::not_found("Kategori transaksi tidak ditemukan"))?;
        if !cat.is_active {
            return Err(AppError::bad_request(format!(
                "Kategori transaksi {} tidak aktif",
                cat.code
            )));
        }
        if line.fund_id != Some(cat.fund_id) {
            return Err(AppError::bad_request(
                "Kategori transaksi tidak termasuk pada dana yang ditentukan",
            ));
        }
    }
    Ok(())
}
