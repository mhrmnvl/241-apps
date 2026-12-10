use std::collections::HashSet;

use platform_core::error::AppError;
use sqlx::{FromRow, PgExecutor};
use uuid::Uuid;

use super::domain::PostedIntegrationJournalRef;
use crate::shared::enums::JournalSourceType;

#[derive(FromRow)]
struct PostedIntegrationDbRow {
    id: Uuid,
    entry_number: String,
    source_id: Option<Uuid>,
    source_ref: String,
    cash_net_outflow: i64,
}

pub(super) async fn find_posted_by_source_refs<'e, E>(
    executor: E,
    source_type: JournalSourceType,
    source_refs: &[String],
) -> Result<Vec<PostedIntegrationJournalRef>, AppError>
where
    E: PgExecutor<'e>,
{
    let mut seen = HashSet::with_capacity(source_refs.len());
    let unique: Vec<String> = source_refs
        .iter()
        .filter(|value| seen.insert((*value).as_str()))
        .cloned()
        .collect();
    if unique.is_empty() {
        return Ok(Vec::new());
    }

    let rows: Vec<PostedIntegrationDbRow> = sqlx::query_as(
        "SELECT \
            je.id, \
            je.entry_number, \
            je.source_id, \
            je.source_ref, \
            COALESCE( \
                SUM( \
                    CASE \
                        WHEN ca.id IS NOT NULL OR a.code LIKE '11%' THEN jl.credit - jl.debit \
                        ELSE 0 \
                    END \
                ), \
                0 \
            )::BIGINT AS cash_net_outflow \
         FROM journal_entries je \
         LEFT JOIN journal_lines jl ON jl.journal_entry_id = je.id \
         LEFT JOIN accounts a ON a.id = jl.account_id \
         LEFT JOIN cash_accounts ca ON ca.coa_account_id = a.id \
         WHERE je.source_type = $1 \
           AND je.status = 'POSTED' \
           AND je.source_ref = ANY($2) \
         GROUP BY je.id, je.entry_number, je.source_id, je.source_ref \
         ORDER BY je.created_at ASC, je.id ASC",
    )
    .bind(source_type.as_str())
    .bind(&unique)
    .fetch_all(executor)
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| PostedIntegrationJournalRef {
            id: row.id,
            entry_number: row.entry_number,
            source_id: row.source_id,
            source_ref: row.source_ref,
            cash_net_outflow: row.cash_net_outflow,
        })
        .collect())
}
