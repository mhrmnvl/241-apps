use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::journals::domain::{assert_directly_reversible, validate_reason};
use crate::modules::journals::dto::{JournalEntryDto, ReverseJournalRequest};
use crate::modules::journals::repo::reader::find_header_tx;
use crate::modules::ledger::{ReverseJournalInput, reverse_journal_tx};
use crate::state::FinanceState;

pub(crate) async fn execute(
    state: &FinanceState,
    journal_entry_id: Uuid,
    request: ReverseJournalRequest,
    actor_id: Uuid,
) -> Result<JournalEntryDto, AppError> {
    let reason = validate_reason(&request.reason)?;

    let mut tx = state.pool.begin().await?;
    let header = find_header_tx(&mut tx, journal_entry_id)
        .await?
        .ok_or_else(|| AppError::not_found("Entri jurnal tidak ditemukan"))?;
    assert_directly_reversible(header.source_type, header.source_id, &header.entry_number)?;

    let reversal = reverse_journal_tx(
        &mut tx,
        ReverseJournalInput {
            journal_entry_id,
            reversed_by: actor_id,
            reversal_date: request.reversal_date,
            description: Some(reason.clone()),
            check_balances: true,
        },
    )
    .await?;
    tx.commit().await?;

    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_id.to_string()),
            action: "finance-journals.reverse".to_owned(),
            resource: "finance-journals".to_owned(),
            resource_id: Some(reversal.id.to_string()),
            metadata: Some(json!({
                "entryNumber": reversal.entry_number,
                "reversesEntryId": journal_entry_id,
                "entryDate": reversal.entry_date.format("%Y-%m-%d").to_string(),
                "reason": reason,
            })),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;

    Ok(JournalEntryDto::from(reversal))
}
